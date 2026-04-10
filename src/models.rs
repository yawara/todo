use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq, Eq)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub priority: TodoPriority,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
#[sqlx(type_name = "TEXT", rename_all = "lowercase")]
pub enum TodoPriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTodoPayload {
    pub title: String,
    pub priority: TodoPriority,
    pub due_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateTodoPayload {
    pub title: Option<String>,
    pub completed: Option<bool>,
    pub priority: Option<TodoPriority>,
    #[serde(default, skip_serializing_if = "NullableDateUpdate::is_missing")]
    pub due_date: NullableDateUpdate,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateAllTodosPayload {
    pub completed: Option<bool>,
}

#[derive(Debug)]
pub struct ValidatedCreateTodo {
    pub title: String,
    pub priority: TodoPriority,
    pub due_date: Option<String>,
}

#[derive(Debug)]
pub struct ValidatedUpdateTodo {
    pub title: Option<String>,
    pub completed: Option<bool>,
    pub priority: Option<TodoPriority>,
    pub due_date: Option<Option<String>>,
}

#[derive(Debug)]
pub struct ValidatedUpdateAllTodos {
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum NullableDateUpdate {
    #[default]
    Missing,
    Null,
    Value(String),
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum HistoryActionType {
    Create,
    Edit,
    Toggle,
    Delete,
    ClearCompleted,
    ToggleAll,
    Undo,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[sqlx(type_name = "TEXT", rename_all = "snake_case")]
pub enum HistoryEntityScope {
    Single,
    Batch,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq, Eq)]
pub struct HistoryEntry {
    pub id: i64,
    pub action_type: HistoryActionType,
    pub entity_scope: HistoryEntityScope,
    pub before_state_json: String,
    pub after_state_json: String,
    pub created_at: String,
    pub undo_target_id: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HistorySummary {
    pub id: i64,
    pub action_type: HistoryActionType,
    pub occurred_at: String,
    pub affected_count: usize,
    pub summary: String,
    pub undone: bool,
    pub undoable: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UndoHistoryResponse {
    pub todos: Vec<Todo>,
    pub history: Vec<HistorySummary>,
}

impl TryFrom<CreateTodoPayload> for ValidatedCreateTodo {
    type Error = ValidationError;

    fn try_from(value: CreateTodoPayload) -> Result<Self, Self::Error> {
        let title = normalize_title(&value.title)?;
        let due_date = value
            .due_date
            .as_deref()
            .map(normalize_due_date)
            .transpose()?;

        Ok(Self {
            title,
            priority: value.priority,
            due_date,
        })
    }
}

impl TryFrom<UpdateTodoPayload> for ValidatedUpdateTodo {
    type Error = ValidationError;

    fn try_from(value: UpdateTodoPayload) -> Result<Self, Self::Error> {
        let title = value
            .title
            .map(|title| normalize_title(&title))
            .transpose()?;
        let due_date = match value.due_date {
            NullableDateUpdate::Missing => None,
            NullableDateUpdate::Null => Some(None),
            NullableDateUpdate::Value(due_date) => Some(Some(normalize_due_date(&due_date)?)),
        };

        if title.is_none()
            && value.completed.is_none()
            && value.priority.is_none()
            && due_date.is_none()
        {
            return Err(ValidationError::new(
                "Provide at least one of `title`, `completed`, `priority`, or `due_date`.",
            ));
        }

        Ok(Self {
            title,
            completed: value.completed,
            priority: value.priority,
            due_date,
        })
    }
}

impl TryFrom<UpdateAllTodosPayload> for ValidatedUpdateAllTodos {
    type Error = ValidationError;

    fn try_from(value: UpdateAllTodosPayload) -> Result<Self, Self::Error> {
        let completed = value.completed.ok_or_else(|| {
            ValidationError::new("Provide `completed` for the todo collection update.")
        })?;

        Ok(Self { completed })
    }
}

#[derive(Debug)]
pub struct ValidationError {
    message: String,
}

impl ValidationError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

fn normalize_title(title: &str) -> Result<String, ValidationError> {
    let trimmed = title.trim();
    if trimmed.is_empty() {
        return Err(ValidationError::new("Todo title cannot be empty."));
    }

    Ok(trimmed.to_owned())
}

fn normalize_due_date(due_date: &str) -> Result<String, ValidationError> {
    let trimmed = due_date.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(ValidationError::new(
            "Due date must use the YYYY-MM-DD format.",
        ));
    }

    let year = parse_date_part(&trimmed[0..4], "year")?;
    let month = parse_date_part(&trimmed[5..7], "month")?;
    let day = parse_date_part(&trimmed[8..10], "day")?;

    if !is_valid_date(year, month, day) {
        return Err(ValidationError::new(
            "Due date must be a real calendar date.",
        ));
    }

    Ok(trimmed.to_owned())
}

fn parse_date_part(value: &str, _label: &str) -> Result<u32, ValidationError> {
    value
        .parse::<u32>()
        .map_err(|_| ValidationError::new("Due date must use the YYYY-MM-DD format."))
}

fn is_valid_date(year: u32, month: u32, day: u32) -> bool {
    if !(1..=12).contains(&month) {
        return false;
    }

    let max_day = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => return false,
    };

    (1..=max_day).contains(&day)
}

fn is_leap_year(year: u32) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

impl NullableDateUpdate {
    fn is_missing(value: &Self) -> bool {
        matches!(value, Self::Missing)
    }
}

impl Serialize for NullableDateUpdate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Missing | Self::Null => serializer.serialize_none(),
            Self::Value(value) => serializer.serialize_str(value),
        }
    }
}

impl<'de> Deserialize<'de> for NullableDateUpdate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = Option::<String>::deserialize(deserializer)?;
        Ok(match value {
            Some(value) => Self::Value(value),
            None => Self::Null,
        })
    }
}
