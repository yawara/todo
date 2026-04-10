use actix_web::{
    HttpResponse, Responder,
    web::{self, Data, Json, Path, ServiceConfig},
};
use serde::Serialize;

use crate::{
    AppState, db,
    models::{
        CreateTodoPayload, UpdateAllTodosPayload, UpdateTodoPayload, ValidatedCreateTodo,
        ValidatedUpdateAllTodos, ValidatedUpdateTodo,
    },
};

#[derive(Debug, Serialize)]
struct ErrorResponse<'a> {
    error: &'a str,
}

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.service(
        web::scope("/todos")
            .route("", web::get().to(list_todos))
            .route("", web::post().to(create_todo))
            .route("", web::patch().to(update_all_todos))
            .route("/completed", web::delete().to(delete_completed_todos))
            .route("/{id}", web::patch().to(update_todo))
            .route("/{id}", web::delete().to(delete_todo)),
    );
}

async fn list_todos(state: Data<AppState>) -> impl Responder {
    match db::list_todos(&state.pool).await {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(error) => internal_error(error),
    }
}

async fn create_todo(state: Data<AppState>, payload: Json<CreateTodoPayload>) -> impl Responder {
    let input = match ValidatedCreateTodo::try_from(payload.into_inner()) {
        Ok(input) => input,
        Err(error) => return bad_request(error.message()),
    };

    match db::create_todo(&state.pool, input).await {
        Ok(todo) => HttpResponse::Created().json(todo),
        Err(error) => internal_error(error),
    }
}

async fn update_todo(
    state: Data<AppState>,
    id: Path<i64>,
    payload: Json<UpdateTodoPayload>,
) -> impl Responder {
    let input = match ValidatedUpdateTodo::try_from(payload.into_inner()) {
        Ok(input) => input,
        Err(error) => return bad_request(error.message()),
    };

    match db::update_todo(&state.pool, id.into_inner(), input).await {
        Ok(Some(todo)) => HttpResponse::Ok().json(todo),
        Ok(None) => not_found("Todo not found."),
        Err(error) => internal_error(error),
    }
}

async fn update_all_todos(
    state: Data<AppState>,
    payload: Json<UpdateAllTodosPayload>,
) -> impl Responder {
    let input = match ValidatedUpdateAllTodos::try_from(payload.into_inner()) {
        Ok(input) => input,
        Err(error) => return bad_request(error.message()),
    };

    match db::update_all_todos(&state.pool, input).await {
        Ok(todos) => HttpResponse::Ok().json(todos),
        Err(error) => internal_error(error),
    }
}

async fn delete_todo(state: Data<AppState>, id: Path<i64>) -> impl Responder {
    match db::delete_todo(&state.pool, id.into_inner()).await {
        Ok(true) => HttpResponse::NoContent().finish(),
        Ok(false) => not_found("Todo not found."),
        Err(error) => internal_error(error),
    }
}

async fn delete_completed_todos(state: Data<AppState>) -> impl Responder {
    match db::delete_completed_todos(&state.pool).await {
        Ok(_) => HttpResponse::NoContent().finish(),
        Err(error) => internal_error(error),
    }
}

fn bad_request(message: &str) -> HttpResponse {
    HttpResponse::BadRequest().json(ErrorResponse { error: message })
}

fn not_found(message: &str) -> HttpResponse {
    HttpResponse::NotFound().json(ErrorResponse { error: message })
}

fn internal_error(error: impl std::fmt::Display) -> HttpResponse {
    log::error!("{error}");
    HttpResponse::InternalServerError().json(ErrorResponse {
        error: "Internal server error.",
    })
}
