use actix_web::{
    HttpResponse, Responder,
    web::{self, Data, Path, ServiceConfig},
};
use serde::Serialize;

use crate::{AppState, db, db::UndoHistoryError};

#[derive(Debug, Serialize)]
struct ErrorResponse<'a> {
    error: &'a str,
}

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(
        web::scope("/history")
            .route("", web::get().to(list_history))
            .route("/{id}/undo", web::post().to(undo_history_entry)),
    );
}

async fn list_history(state: Data<AppState>) -> impl Responder {
    match db::list_history(&state.pool).await {
        Ok(history) => HttpResponse::Ok().json(history),
        Err(error) => internal_error(error),
    }
}

async fn undo_history_entry(state: Data<AppState>, id: Path<i64>) -> impl Responder {
    match db::undo_history_action(&state.pool, id.into_inner()).await {
        Ok(response) => HttpResponse::Ok().json(response),
        Err(UndoHistoryError::NotFound) => not_found("History entry not found."),
        Err(UndoHistoryError::Conflict(message)) => conflict(message),
        Err(UndoHistoryError::Store(error)) => internal_error(error),
    }
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(ErrorResponse { error: message })
}

fn conflict(message: &str) -> HttpResponse {
    HttpResponse::Conflict().json(ErrorResponse { error: message })
}

fn internal_error(error: impl std::fmt::Display) -> HttpResponse {
    log::error!("{error}");
    HttpResponse::InternalServerError().json(ErrorResponse {
        error: "Internal server error.",
    })
}
