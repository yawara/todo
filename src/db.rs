use std::{fs, path::Path};

use sqlx::{SqlitePool, sqlite::SqlitePoolOptions};

use crate::models::{Todo, ValidatedCreateTodo, ValidatedUpdateAllTodos, ValidatedUpdateTodo};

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

pub async fn list_todos(pool: &SqlitePool) -> Result<Vec<Todo>, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        r#"
        SELECT id, title, completed, created_at, updated_at
        FROM todos
        ORDER BY id DESC
        "#,
    )
    .fetch_all(pool)
    .await
}

pub async fn create_todo(
    pool: &SqlitePool,
    input: ValidatedCreateTodo,
) -> Result<Todo, sqlx::Error> {
    sqlx::query_as::<_, Todo>(
        r#"
        INSERT INTO todos (title, completed)
        VALUES (?1, 0)
        RETURNING id, title, completed, created_at, updated_at
        "#,
    )
    .bind(input.title)
    .fetch_one(pool)
    .await
}

pub async fn update_todo(
    pool: &SqlitePool,
    id: i64,
    input: ValidatedUpdateTodo,
) -> Result<Option<Todo>, sqlx::Error> {
    match (input.title, input.completed) {
        (Some(title), Some(completed)) => {
            sqlx::query_as::<_, Todo>(
                r#"
                UPDATE todos
                SET title = ?1, completed = ?2, updated_at = CURRENT_TIMESTAMP
                WHERE id = ?3
                RETURNING id, title, completed, created_at, updated_at
                "#,
            )
            .bind(title)
            .bind(completed)
            .bind(id)
            .fetch_optional(pool)
            .await
        }
        (Some(title), None) => {
            sqlx::query_as::<_, Todo>(
                r#"
                UPDATE todos
                SET title = ?1, updated_at = CURRENT_TIMESTAMP
                WHERE id = ?2
                RETURNING id, title, completed, created_at, updated_at
                "#,
            )
            .bind(title)
            .bind(id)
            .fetch_optional(pool)
            .await
        }
        (None, Some(completed)) => {
            sqlx::query_as::<_, Todo>(
                r#"
                UPDATE todos
                SET completed = ?1, updated_at = CURRENT_TIMESTAMP
                WHERE id = ?2
                RETURNING id, title, completed, created_at, updated_at
                "#,
            )
            .bind(completed)
            .bind(id)
            .fetch_optional(pool)
            .await
        }
        (None, None) => Ok(None),
    }
}

pub async fn update_all_todos(
    pool: &SqlitePool,
    input: ValidatedUpdateAllTodos,
) -> Result<Vec<Todo>, sqlx::Error> {
    let mut transaction = pool.begin().await?;

    sqlx::query(
        r#"
        UPDATE todos
        SET completed = ?1, updated_at = CURRENT_TIMESTAMP
        "#,
    )
    .bind(input.completed)
    .execute(transaction.as_mut())
    .await?;

    let todos = sqlx::query_as::<_, Todo>(
        r#"
        SELECT id, title, completed, created_at, updated_at
        FROM todos
        ORDER BY id DESC
        "#,
    )
    .fetch_all(transaction.as_mut())
    .await?;

    transaction.commit().await?;

    Ok(todos)
}

pub async fn delete_todo(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM todos
        WHERE id = ?1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() == 1)
}

pub async fn delete_completed_todos(pool: &SqlitePool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"
        DELETE FROM todos
        WHERE completed = 1
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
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
