use std::{fs, path::Path};

use sqlx::{Executor, Sqlite, SqlitePool, sqlite::SqlitePoolOptions};

use crate::models::{
    HistoryActionType, HistoryEntityScope, HistoryEntry, HistorySummary, Todo, UndoHistoryResponse,
    ValidatedCreateTodo, ValidatedUpdateAllTodos, ValidatedUpdateTodo,
};

const TODO_COLUMNS: &str = "id, title, completed, priority, due_date, created_at, updated_at";
const TODO_ORDER_BY: &str = r#"
    ORDER BY
        completed ASC,
        CASE WHEN due_date IS NULL THEN 1 ELSE 0 END ASC,
        due_date ASC,
        CASE priority
            WHEN 'high' THEN 0
            WHEN 'medium' THEN 1
            ELSE 2
        END ASC,
        updated_at DESC,
        id DESC
"#;

#[derive(Debug)]
pub enum StoreError {
    Database(sqlx::Error),
    Json(serde_json::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(f, "{error}"),
            Self::Json(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for StoreError {}

impl From<sqlx::Error> for StoreError {
    fn from(value: sqlx::Error) -> Self {
        Self::Database(value)
    }
}

impl From<serde_json::Error> for StoreError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Debug)]
pub enum UndoHistoryError {
    Conflict(&'static str),
    NotFound,
    Store(StoreError),
}

impl std::fmt::Display for UndoHistoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Conflict(message) => write!(f, "{message}"),
            Self::NotFound => write!(f, "History entry not found."),
            Self::Store(error) => write!(f, "{error}"),
        }
    }
}

impl std::error::Error for UndoHistoryError {}

impl From<StoreError> for UndoHistoryError {
    fn from(value: StoreError) -> Self {
        Self::Store(value)
    }
}

pub async fn create_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    ensure_sqlite_file_exists(database_url).map_err(sqlx::Error::Io)?;
    SqlitePoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &SqlitePool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<Todo>, StoreError> {
    list_todos_with_executor(pool)
        .await
        .map_err(StoreError::from)
}

pub async fn create_todo(
    pool: &SqlitePool,
    input: ValidatedCreateTodo,
) -> Result<Todo, StoreError> {
    let mut transaction = pool.begin().await?;

    let todo = sqlx::query_as::<_, Todo>(&format!(
        r#"
        INSERT INTO todos (title, completed, priority, due_date)
        VALUES (?1, 0, ?2, ?3)
        RETURNING {TODO_COLUMNS}
        "#
    ))
    .bind(input.title)
    .bind(input.priority)
    .bind(input.due_date)
    .fetch_one(transaction.as_mut())
    .await?;

    record_history(
        transaction.as_mut(),
        HistoryActionType::Create,
        HistoryEntityScope::Single,
        &[],
        std::slice::from_ref(&todo),
    )
    .await?;

    transaction.commit().await?;

    Ok(todo)
}

pub async fn update_todo(
    pool: &SqlitePool,
    id: i64,
    input: ValidatedUpdateTodo,
) -> Result<Option<Todo>, StoreError> {
    let mut transaction = pool.begin().await?;
    let Some(current) = fetch_todo_by_id(transaction.as_mut(), id).await? else {
        return Ok(None);
    };

    let has_title_update = input.title.is_some();
    let has_priority_update = input.priority.is_some();
    let has_due_date_update = input.due_date.is_some();
    let next_title = input.title.unwrap_or_else(|| current.title.clone());
    let next_completed = input.completed.unwrap_or(current.completed);
    let next_priority = input.priority.unwrap_or(current.priority);
    let next_due_date = match input.due_date {
        Some(next_due_date) => next_due_date,
        None => current.due_date.clone(),
    };

    let updated = sqlx::query_as::<_, Todo>(&format!(
        r#"
        UPDATE todos
        SET title = ?1, completed = ?2, priority = ?3, due_date = ?4, updated_at = CURRENT_TIMESTAMP
        WHERE id = ?5
        RETURNING {TODO_COLUMNS}
        "#
    ))
    .bind(next_title)
    .bind(next_completed)
    .bind(next_priority)
    .bind(next_due_date)
    .bind(id)
    .fetch_one(transaction.as_mut())
    .await?;

    let action_type = if input.completed.is_some()
        && !has_title_update
        && !has_priority_update
        && !has_due_date_update
    {
        HistoryActionType::Toggle
    } else {
        HistoryActionType::Edit
    };

    record_history(
        transaction.as_mut(),
        action_type,
        HistoryEntityScope::Single,
        std::slice::from_ref(&current),
        std::slice::from_ref(&updated),
    )
    .await?;

    transaction.commit().await?;

    Ok(Some(updated))
}

pub async fn update_all_todos(
    pool: &SqlitePool,
    input: ValidatedUpdateAllTodos,
) -> Result<Vec<Todo>, StoreError> {
    let mut transaction = pool.begin().await?;
    let before = list_todos_with_executor(transaction.as_mut()).await?;

    if before.is_empty() {
        transaction.commit().await?;
        return Ok(before);
    }

    sqlx::query(
        r#"
        UPDATE todos
        SET completed = ?1, updated_at = CURRENT_TIMESTAMP
        "#,
    )
    .bind(input.completed)
    .execute(transaction.as_mut())
    .await?;

    let after = list_todos_with_executor(transaction.as_mut()).await?;
    record_history(
        transaction.as_mut(),
        HistoryActionType::ToggleAll,
        HistoryEntityScope::Batch,
        &before,
        &after,
    )
    .await?;

    transaction.commit().await?;

    Ok(after)
}

pub async fn delete_todo(pool: &SqlitePool, id: i64) -> Result<bool, StoreError> {
    let mut transaction = pool.begin().await?;
    let Some(todo) = fetch_todo_by_id(transaction.as_mut(), id).await? else {
        return Ok(false);
    };

    sqlx::query(
        r#"
        DELETE FROM todos
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .execute(transaction.as_mut())
    .await?;

    record_history(
        transaction.as_mut(),
        HistoryActionType::Delete,
        HistoryEntityScope::Single,
        std::slice::from_ref(&todo),
        &[],
    )
    .await?;

    transaction.commit().await?;

    Ok(true)
}

pub async fn delete_completed_todos(pool: &SqlitePool) -> Result<u64, StoreError> {
    let mut transaction = pool.begin().await?;
    let completed = list_todos_matching_completion(transaction.as_mut(), true).await?;
    if completed.is_empty() {
        transaction.commit().await?;
        return Ok(0);
    }

    let result = sqlx::query(
        r#"
        DELETE FROM todos
        WHERE completed = 1
        "#,
    )
    .execute(transaction.as_mut())
    .await?;

    record_history(
        transaction.as_mut(),
        HistoryActionType::ClearCompleted,
        HistoryEntityScope::Batch,
        &completed,
        &[],
    )
    .await?;

    transaction.commit().await?;

    Ok(result.rows_affected())
}

pub async fn list_history(pool: &SqlitePool) -> Result<Vec<HistorySummary>, StoreError> {
    let entries = list_history_entries_with_executor(pool).await?;
    build_history_summaries(entries)
}

pub async fn undo_history_action(
    pool: &SqlitePool,
    id: i64,
) -> Result<UndoHistoryResponse, UndoHistoryError> {
    let mut transaction = pool.begin().await.map_err(StoreError::from)?;

    let Some(entry) = fetch_history_entry(transaction.as_mut(), id)
        .await
        .map_err(StoreError::from)?
    else {
        return Err(UndoHistoryError::NotFound);
    };

    if entry.action_type == HistoryActionType::Undo
        || history_entry_has_undo_marker(transaction.as_mut(), entry.id)
            .await
            .map_err(StoreError::from)?
    {
        return Err(UndoHistoryError::Conflict(
            "Only the latest undoable action can be undone.",
        ));
    }

    let Some(latest_undoable) = fetch_latest_undoable_history_entry(transaction.as_mut())
        .await
        .map_err(StoreError::from)?
    else {
        return Err(UndoHistoryError::Conflict(
            "Only the latest undoable action can be undone.",
        ));
    };

    if latest_undoable.id != entry.id {
        return Err(UndoHistoryError::Conflict(
            "Only the latest undoable action can be undone.",
        ));
    }

    match entry.action_type {
        HistoryActionType::Create => {
            let created = deserialize_todos(&entry.after_state_json)?;
            for todo in created {
                sqlx::query(
                    r#"
                    DELETE FROM todos
                    WHERE id = ?1
                    "#,
                )
                .bind(todo.id)
                .execute(transaction.as_mut())
                .await
                .map_err(StoreError::from)?;
            }
        }
        HistoryActionType::Edit | HistoryActionType::Toggle => {
            let before = deserialize_todos(&entry.before_state_json)?;
            restore_todos(transaction.as_mut(), &before).await?;
        }
        HistoryActionType::Delete
        | HistoryActionType::ClearCompleted
        | HistoryActionType::ToggleAll => {
            let before = deserialize_todos(&entry.before_state_json)?;
            restore_todos(transaction.as_mut(), &before).await?;
        }
        HistoryActionType::Undo => {
            return Err(UndoHistoryError::Conflict(
                "Only the latest undoable action can be undone.",
            ));
        }
    }

    sqlx::query(
        r#"
        INSERT INTO todo_history (
            action_type,
            entity_scope,
            before_state_json,
            after_state_json,
            undo_target_id
        )
        VALUES ('undo', ?1, ?2, ?3, ?4)
        "#,
    )
    .bind(entry.entity_scope)
    .bind(&entry.after_state_json)
    .bind(&entry.before_state_json)
    .bind(entry.id)
    .execute(transaction.as_mut())
    .await
    .map_err(StoreError::from)?;

    transaction.commit().await.map_err(StoreError::from)?;

    let todos = list_todos(pool).await.map_err(UndoHistoryError::from)?;
    let history = list_history(pool).await.map_err(UndoHistoryError::from)?;

    Ok(UndoHistoryResponse { todos, history })
}

async fn list_todos_with_executor<'e, E>(executor: E) -> Result<Vec<Todo>, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, Todo>(&format!(
        r#"
        SELECT {TODO_COLUMNS}
        FROM todos
        {TODO_ORDER_BY}
        "#
    ))
    .fetch_all(executor)
    .await
}

async fn list_todos_matching_completion<'e, E>(
    executor: E,
    completed: bool,
) -> Result<Vec<Todo>, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, Todo>(&format!(
        r#"
        SELECT {TODO_COLUMNS}
        FROM todos
        WHERE completed = ?1
        {TODO_ORDER_BY}
        "#
    ))
    .bind(completed)
    .fetch_all(executor)
    .await
}

async fn fetch_todo_by_id<'e, E>(executor: E, id: i64) -> Result<Option<Todo>, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, Todo>(&format!(
        r#"
        SELECT {TODO_COLUMNS}
        FROM todos
        WHERE id = ?1
        "#
    ))
    .bind(id)
    .fetch_optional(executor)
    .await
}

async fn record_history<'e, E>(
    executor: E,
    action_type: HistoryActionType,
    entity_scope: HistoryEntityScope,
    before: &[Todo],
    after: &[Todo],
) -> Result<(), StoreError>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query(
        r#"
        INSERT INTO todo_history (
            action_type,
            entity_scope,
            before_state_json,
            after_state_json
        )
        VALUES (?1, ?2, ?3, ?4)
        "#,
    )
    .bind(action_type)
    .bind(entity_scope)
    .bind(serialize_todos(before)?)
    .bind(serialize_todos(after)?)
    .execute(executor)
    .await?;

    Ok(())
}

async fn list_history_entries_with_executor<'e, E>(
    executor: E,
) -> Result<Vec<HistoryEntry>, StoreError>
where
    E: Executor<'e, Database = Sqlite>,
{
    let entries = sqlx::query_as::<_, HistoryEntry>(
        r#"
        SELECT
            id,
            action_type,
            entity_scope,
            before_state_json,
            after_state_json,
            created_at,
            undo_target_id
        FROM todo_history
        ORDER BY id DESC
        "#,
    )
    .fetch_all(executor)
    .await?;

    Ok(entries)
}

async fn fetch_history_entry<'e, E>(
    executor: E,
    id: i64,
) -> Result<Option<HistoryEntry>, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, HistoryEntry>(
        r#"
        SELECT
            id,
            action_type,
            entity_scope,
            before_state_json,
            after_state_json,
            created_at,
            undo_target_id
        FROM todo_history
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .fetch_optional(executor)
    .await
}

async fn fetch_latest_undoable_history_entry<'e, E>(
    executor: E,
) -> Result<Option<HistoryEntry>, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    sqlx::query_as::<_, HistoryEntry>(
        r#"
        SELECT
            id,
            action_type,
            entity_scope,
            before_state_json,
            after_state_json,
            created_at,
            undo_target_id
        FROM todo_history
        WHERE action_type <> 'undo'
          AND NOT EXISTS (
              SELECT 1
              FROM todo_history undo_events
              WHERE undo_events.action_type = 'undo'
                AND undo_events.undo_target_id = todo_history.id
          )
        ORDER BY id DESC
        LIMIT 1
        "#,
    )
    .fetch_optional(executor)
    .await
}

async fn restore_todos(
    executor: &mut sqlx::SqliteConnection,
    todos: &[Todo],
) -> Result<(), StoreError> {
    for todo in todos {
        sqlx::query(
            r#"
            INSERT INTO todos (id, title, completed, priority, due_date, created_at, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
            ON CONFLICT(id) DO UPDATE SET
                title = excluded.title,
                completed = excluded.completed,
                priority = excluded.priority,
                due_date = excluded.due_date,
                created_at = excluded.created_at,
                updated_at = excluded.updated_at
            "#,
        )
        .bind(todo.id)
        .bind(&todo.title)
        .bind(todo.completed)
        .bind(todo.priority)
        .bind(&todo.due_date)
        .bind(&todo.created_at)
        .bind(&todo.updated_at)
        .execute(&mut *executor)
        .await?;
    }

    Ok(())
}

async fn history_entry_has_undo_marker<'e, E>(executor: E, id: i64) -> Result<bool, sqlx::Error>
where
    E: Executor<'e, Database = Sqlite>,
{
    let count = sqlx::query_scalar::<_, i64>(
        r#"
        SELECT COUNT(*)
        FROM todo_history
        WHERE action_type = 'undo' AND undo_target_id = ?1
        "#,
    )
    .bind(id)
    .fetch_one(executor)
    .await?;

    Ok(count > 0)
}

fn build_history_summaries(entries: Vec<HistoryEntry>) -> Result<Vec<HistorySummary>, StoreError> {
    let undone_ids = list_undone_target_ids(&entries);
    let latest_undoable_id = entries
        .iter()
        .find(|entry| {
            entry.action_type != HistoryActionType::Undo && !undone_ids.contains(&entry.id)
        })
        .map(|entry| entry.id);

    entries
        .into_iter()
        .filter(|entry| entry.action_type != HistoryActionType::Undo)
        .map(|entry| {
            let before = deserialize_todos(&entry.before_state_json)?;
            let after = deserialize_todos(&entry.after_state_json)?;
            let affected_count = before.len().max(after.len());
            let summary = build_summary(&entry.action_type, &before, &after);

            Ok(HistorySummary {
                id: entry.id,
                action_type: entry.action_type,
                occurred_at: entry.created_at,
                affected_count,
                summary,
                undone: undone_ids.contains(&entry.id),
                undoable: !undone_ids.contains(&entry.id) && Some(entry.id) == latest_undoable_id,
            })
        })
        .collect()
}

fn list_undone_target_ids(entries: &[HistoryEntry]) -> std::collections::HashSet<i64> {
    entries
        .iter()
        .filter_map(|entry| entry.undo_target_id)
        .collect()
}

fn build_summary(action_type: &HistoryActionType, before: &[Todo], after: &[Todo]) -> String {
    match action_type {
        HistoryActionType::Create => format!("Created \"{}\".", after[0].title),
        HistoryActionType::Edit => format!("Edited \"{}\".", after[0].title),
        HistoryActionType::Toggle => {
            if after[0].completed {
                format!("Completed \"{}\".", after[0].title)
            } else {
                format!("Reopened \"{}\".", after[0].title)
            }
        }
        HistoryActionType::Delete => format!("Deleted \"{}\".", before[0].title),
        HistoryActionType::ClearCompleted => {
            format!("Cleared {} completed todos.", before.len())
        }
        HistoryActionType::ToggleAll => {
            let completed = after.first().map(|todo| todo.completed).unwrap_or(false);
            if completed {
                format!("Marked {} todos completed.", after.len())
            } else {
                format!("Marked {} todos active.", after.len())
            }
        }
        HistoryActionType::Undo => "Undid a previous action.".to_owned(),
    }
}

fn serialize_todos(todos: &[Todo]) -> Result<String, StoreError> {
    serde_json::to_string(todos).map_err(StoreError::from)
}

fn deserialize_todos(value: &str) -> Result<Vec<Todo>, StoreError> {
    serde_json::from_str(value).map_err(StoreError::from)
}

fn ensure_sqlite_file_exists(database_url: &str) -> std::io::Result<()> {
    const PREFIX: &str = "sqlite://";

    if !database_url.starts_with(PREFIX) {
        return Ok(());
    }

    let path = &database_url[PREFIX.len()..];
    if path.is_empty() || path == ":memory:" || path.starts_with('?') {
        return Ok(());
    }

    let filesystem_path = Path::new(path);
    if let Some(parent) = filesystem_path.parent() {
        fs::create_dir_all(parent)?;
    }

    if !filesystem_path.exists() {
        let _ = fs::File::create(filesystem_path)?;
    }

    Ok(())
}
