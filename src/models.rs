use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq, Eq)]
pub struct Todo {
    pub id: i64,
    pub title: String,
    pub completed: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTodoPayload {
    pub title: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateTodoPayload {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateAllTodosPayload {
    pub completed: Option<bool>,
}

#[derive(Debug)]
pub struct ValidatedCreateTodo {
    pub title: String,
}

#[derive(Debug)]
pub struct ValidatedUpdateTodo {
    pub title: Option<String>,
    pub completed: Option<bool>,
}

#[derive(Debug)]
pub struct ValidatedUpdateAllTodos {
    pub completed: bool,
}

impl TryFrom<CreateTodoPayload> for ValidatedCreateTodo {
    type Error = ValidationError;

    fn try_from(value: CreateTodoPayload) -> Result<Self, Self::Error> {
        let title = normalize_title(&value.title)?;
        Ok(Self { title })
    }
}

impl TryFrom<UpdateTodoPayload> for ValidatedUpdateTodo {
    type Error = ValidationError;

    fn try_from(value: UpdateTodoPayload) -> Result<Self, Self::Error> {
        let title = value
            .title
            .map(|title| normalize_title(&title))
            .transpose()?;
        if title.is_none() && value.completed.is_none() {
            return Err(ValidationError::new(
                "Provide at least one of `title` or `completed`.",
            ));
        }

        Ok(Self {
            title,
            completed: value.completed,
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
