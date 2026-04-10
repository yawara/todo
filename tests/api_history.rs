use actix_web::{App, http::StatusCode, test, web};
use tempfile::TempDir;
use todo_app::{
    AppState, config, db,
    models::{
        CreateTodoPayload, HistorySummary, NullableDateUpdate, Todo, TodoPriority,
        UndoHistoryResponse, UpdateAllTodosPayload, UpdateTodoPayload,
    },
    routes,
};

async fn setup_state() -> (TempDir, web::Data<AppState>) {
    let temp_dir = TempDir::new().expect("temp dir");
    let database_url =
        config::sqlite_url_for_path(&temp_dir.path().join("test.db")).expect("sqlite url");
    let pool = db::create_pool(&database_url).await.expect("pool");
    db::run_migrations(&pool).await.expect("migrations");

    let state = web::Data::new(AppState {
        pool,
        frontend_dist_dir: None,
    });

    (temp_dir, state)
}

fn create_payload(title: &str) -> CreateTodoPayload {
    CreateTodoPayload {
        title: title.to_owned(),
        priority: TodoPriority::Medium,
        due_date: None,
    }
}

#[actix_web::test]
async fn create_and_delete_are_visible_in_history_and_latest_delete_can_be_undone() {
    let (_temp_dir, state) = setup_state().await;
    let app = test::init_service(
        App::new().app_data(state).service(
            web::scope("/api")
                .configure(routes::todos::configure)
                .configure(routes::history::configure),
        ),
    )
    .await;

    let create_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Restore me"))
        .to_request();
    let created: Todo = test::call_and_read_body_json(&app, create_request).await;

    let delete_request = test::TestRequest::delete()
        .uri(&format!("/api/todos/{}", created.id))
        .to_request();
    let delete_response = test::call_service(&app, delete_request).await;
    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

    let history_request = test::TestRequest::get().uri("/api/history").to_request();
    let history: Vec<HistorySummary> = test::call_and_read_body_json(&app, history_request).await;
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].summary, "Deleted \"Restore me\".");
    assert!(history[0].undoable);
    assert!(!history[1].undoable);

    let undo_request = test::TestRequest::post()
        .uri(&format!("/api/history/{}/undo", history[0].id))
        .to_request();
    let response: UndoHistoryResponse = test::call_and_read_body_json(&app, undo_request).await;

    assert_eq!(response.todos.len(), 1);
    assert_eq!(response.todos[0].title, "Restore me");
    assert!(response.history[0].undone);
}

#[actix_web::test]
async fn stale_undo_attempt_returns_conflict() {
    let (_temp_dir, state) = setup_state().await;
    let app = test::init_service(
        App::new().app_data(state).service(
            web::scope("/api")
                .configure(routes::todos::configure)
                .configure(routes::history::configure),
        ),
    )
    .await;

    let first_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("First"))
        .to_request();
    let first: Todo = test::call_and_read_body_json(&app, first_request).await;

    let second_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Second"))
        .to_request();
    let second: Todo = test::call_and_read_body_json(&app, second_request).await;

    let toggle_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", second.id))
        .set_json(UpdateTodoPayload {
            title: None,
            completed: Some(true),
            priority: None,
            due_date: NullableDateUpdate::Missing,
        })
        .to_request();
    let _: Todo = test::call_and_read_body_json(&app, toggle_request).await;

    let history_request = test::TestRequest::get().uri("/api/history").to_request();
    let history: Vec<HistorySummary> = test::call_and_read_body_json(&app, history_request).await;
    let first_history_entry = history
        .iter()
        .find(|entry| entry.summary == "Created \"First\".")
        .expect("first history entry");

    let stale_undo_request = test::TestRequest::post()
        .uri(&format!("/api/history/{}/undo", first_history_entry.id))
        .to_request();
    let stale_response = test::call_service(&app, stale_undo_request).await;
    assert_eq!(stale_response.status(), StatusCode::CONFLICT);

    let list_request = test::TestRequest::get().uri("/api/todos").to_request();
    let todos: Vec<Todo> = test::call_and_read_body_json(&app, list_request).await;
    assert_eq!(todos.len(), 2);
    assert!(todos.iter().any(|todo| todo.id == first.id));
}

#[actix_web::test]
async fn clear_completed_batch_undo_restores_deleted_todos_atomically() {
    let (_temp_dir, state) = setup_state().await;
    let app = test::init_service(
        App::new().app_data(state).service(
            web::scope("/api")
                .configure(routes::todos::configure)
                .configure(routes::history::configure),
        ),
    )
    .await;

    let keep_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Keep"))
        .to_request();
    let keep: Todo = test::call_and_read_body_json(&app, keep_request).await;

    let done_one_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Done one"))
        .to_request();
    let done_one: Todo = test::call_and_read_body_json(&app, done_one_request).await;

    let done_two_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Done two"))
        .to_request();
    let done_two: Todo = test::call_and_read_body_json(&app, done_two_request).await;

    for id in [done_one.id, done_two.id] {
        let complete_request = test::TestRequest::patch()
            .uri(&format!("/api/todos/{}", id))
            .set_json(UpdateTodoPayload {
                title: None,
                completed: Some(true),
                priority: None,
                due_date: NullableDateUpdate::Missing,
            })
            .to_request();
        let _: Todo = test::call_and_read_body_json(&app, complete_request).await;
    }

    let clear_request = test::TestRequest::delete()
        .uri("/api/todos/completed")
        .to_request();
    let clear_response = test::call_service(&app, clear_request).await;
    assert_eq!(clear_response.status(), StatusCode::NO_CONTENT);

    let history_request = test::TestRequest::get().uri("/api/history").to_request();
    let history: Vec<HistorySummary> = test::call_and_read_body_json(&app, history_request).await;
    assert_eq!(history[0].summary, "Cleared 2 completed todos.");
    assert_eq!(history[0].affected_count, 2);
    assert!(history[0].undoable);

    let undo_request = test::TestRequest::post()
        .uri(&format!("/api/history/{}/undo", history[0].id))
        .to_request();
    let undo_response: UndoHistoryResponse =
        test::call_and_read_body_json(&app, undo_request).await;

    assert_eq!(undo_response.todos.len(), 3);
    assert!(undo_response.todos.iter().any(|todo| todo.id == keep.id));
    assert!(
        undo_response
            .todos
            .iter()
            .any(|todo| todo.id == done_one.id)
    );
    assert!(
        undo_response
            .todos
            .iter()
            .any(|todo| todo.id == done_two.id)
    );
}

#[actix_web::test]
async fn toggle_all_batch_undo_restores_previous_completion_state() {
    let (_temp_dir, state) = setup_state().await;
    let app = test::init_service(
        App::new().app_data(state).service(
            web::scope("/api")
                .configure(routes::todos::configure)
                .configure(routes::history::configure),
        ),
    )
    .await;

    let first_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("First"))
        .to_request();
    let first: Todo = test::call_and_read_body_json(&app, first_request).await;

    let second_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_payload("Second"))
        .to_request();
    let second: Todo = test::call_and_read_body_json(&app, second_request).await;

    let update_all_request = test::TestRequest::patch()
        .uri("/api/todos")
        .set_json(UpdateAllTodosPayload {
            completed: Some(true),
        })
        .to_request();
    let _: Vec<Todo> = test::call_and_read_body_json(&app, update_all_request).await;

    let history_request = test::TestRequest::get().uri("/api/history").to_request();
    let history: Vec<HistorySummary> = test::call_and_read_body_json(&app, history_request).await;
    assert_eq!(history[0].summary, "Marked 2 todos completed.");

    let undo_request = test::TestRequest::post()
        .uri(&format!("/api/history/{}/undo", history[0].id))
        .to_request();
    let response: UndoHistoryResponse = test::call_and_read_body_json(&app, undo_request).await;

    let restored_first = response
        .todos
        .iter()
        .find(|todo| todo.id == first.id)
        .expect("first todo");
    let restored_second = response
        .todos
        .iter()
        .find(|todo| todo.id == second.id)
        .expect("second todo");

    assert!(!restored_first.completed);
    assert!(!restored_second.completed);
}
