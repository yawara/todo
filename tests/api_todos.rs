use std::{fs, path::Path};

use actix_web::{App, body::to_bytes, http::StatusCode, test, web};
use tempfile::TempDir;
use todo_app::{
    AppState, config, db,
    models::{
        CreateTodoPayload, NullableDateUpdate, Todo, TodoPriority, UpdateAllTodosPayload,
        UpdateTodoPayload,
    },
    routes,
};

async fn setup_state(frontend: Option<&Path>) -> (TempDir, web::Data<AppState>) {
    let temp_dir = TempDir::new().expect("temp dir");
    let database_url =
        config::sqlite_url_for_path(&temp_dir.path().join("test.db")).expect("sqlite url");
    let pool = db::create_pool(&database_url).await.expect("pool");
    db::run_migrations(&pool).await.expect("migrations");

    let state = web::Data::new(AppState {
        pool,
        frontend_dist_dir: frontend.map(|path| path.to_path_buf()),
    });

    (temp_dir, state)
}

fn create_todo_payload(title: &str) -> CreateTodoPayload {
    CreateTodoPayload {
        title: title.to_owned(),
        priority: TodoPriority::Medium,
        due_date: None,
    }
}

#[actix_web::test]
async fn todo_crud_flow_and_restart_persistence_work() {
    let frontend_dir = TempDir::new().expect("frontend dir");
    fs::write(
        frontend_dir.path().join("index.html"),
        "<!doctype html><div id=\"root\"></div>",
    )
    .expect("index");
    let database_dir = TempDir::new().expect("database dir");
    let db_path = database_dir.path().join("todos.db");
    let database_url = config::sqlite_url_for_path(&db_path).expect("sqlite url");

    let first_pool = db::create_pool(&database_url).await.expect("first pool");
    db::run_migrations(&first_pool).await.expect("migrations");
    let first_state = web::Data::new(AppState {
        pool: first_pool,
        frontend_dist_dir: Some(frontend_dir.path().to_path_buf()),
    });

    let first_app = test::init_service(
        App::new()
            .app_data(first_state.clone())
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let create_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("Write tests"))
        .to_request();
    let created: Todo = test::call_and_read_body_json(&first_app, create_request).await;
    assert_eq!(created.title, "Write tests");
    assert!(!created.completed);

    let update_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", created.id))
        .set_json(UpdateTodoPayload {
            title: Some("Write better tests".to_owned()),
            completed: Some(true),
            priority: None,
            due_date: NullableDateUpdate::Missing,
        })
        .to_request();
    let updated: Todo = test::call_and_read_body_json(&first_app, update_request).await;
    assert_eq!(updated.title, "Write better tests");
    assert!(updated.completed);

    drop(first_app);
    drop(first_state);

    let second_pool = db::create_pool(&database_url).await.expect("second pool");
    db::run_migrations(&second_pool).await.expect("migrations");
    let second_state = web::Data::new(AppState {
        pool: second_pool,
        frontend_dist_dir: Some(frontend_dir.path().to_path_buf()),
    });
    let second_app = test::init_service(
        App::new()
            .app_data(second_state.clone())
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let list_request = test::TestRequest::get().uri("/api/todos").to_request();
    let todos: Vec<Todo> = test::call_and_read_body_json(&second_app, list_request).await;
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].title, "Write better tests");
    assert!(todos[0].completed);

    let delete_request = test::TestRequest::delete()
        .uri(&format!("/api/todos/{}", created.id))
        .to_request();
    let delete_response = test::call_service(&second_app, delete_request).await;
    assert_eq!(delete_response.status(), StatusCode::NO_CONTENT);

    let final_list_request = test::TestRequest::get().uri("/api/todos").to_request();
    let final_todos: Vec<Todo> =
        test::call_and_read_body_json(&second_app, final_list_request).await;
    assert!(final_todos.is_empty());
}

#[actix_web::test]
async fn create_rejects_empty_titles() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "   ".to_owned(),
            priority: TodoPriority::Medium,
            due_date: None,
        })
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn patch_requires_at_least_one_field() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let request = test::TestRequest::patch()
        .uri("/api/todos/1")
        .set_json(serde_json::json!({}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn patch_collection_requires_completed_field() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let request = test::TestRequest::patch()
        .uri("/api/todos")
        .set_json(serde_json::json!({}))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn patch_rejects_trimmed_empty_title() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state.clone())
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let create_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("Keep me"))
        .to_request();
    let created: Todo = test::call_and_read_body_json(&app, create_request).await;

    let request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", created.id))
        .set_json(UpdateTodoPayload {
            title: Some("   ".to_owned()),
            completed: None,
            priority: None,
            due_date: NullableDateUpdate::Missing,
        })
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn patch_collection_updates_completion_for_all_todos() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let first_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("First"))
        .to_request();
    let first: Todo = test::call_and_read_body_json(&app, first_request).await;

    let second_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("Second"))
        .to_request();
    let second: Todo = test::call_and_read_body_json(&app, second_request).await;

    let complete_all_request = test::TestRequest::patch()
        .uri("/api/todos")
        .set_json(UpdateAllTodosPayload {
            completed: Some(true),
        })
        .to_request();
    let completed_todos: Vec<Todo> =
        test::call_and_read_body_json(&app, complete_all_request).await;
    assert_eq!(completed_todos.len(), 2);
    assert!(completed_todos.iter().all(|todo| todo.completed));
    assert_eq!(completed_todos[0].id, second.id);
    assert_eq!(completed_todos[1].id, first.id);

    let activate_all_request = test::TestRequest::patch()
        .uri("/api/todos")
        .set_json(UpdateAllTodosPayload {
            completed: Some(false),
        })
        .to_request();
    let active_todos: Vec<Todo> = test::call_and_read_body_json(&app, activate_all_request).await;
    assert_eq!(active_todos.len(), 2);
    assert!(active_todos.iter().all(|todo| !todo.completed));
}

#[actix_web::test]
async fn delete_completed_removes_only_completed_todos() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let keep_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("Keep active"))
        .to_request();
    let keep: Todo = test::call_and_read_body_json(&app, keep_request).await;

    let remove_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(create_todo_payload("Remove completed"))
        .to_request();
    let remove: Todo = test::call_and_read_body_json(&app, remove_request).await;

    let mark_completed_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", remove.id))
        .set_json(UpdateTodoPayload {
            title: None,
            completed: Some(true),
            priority: None,
            due_date: NullableDateUpdate::Missing,
        })
        .to_request();
    let completed: Todo = test::call_and_read_body_json(&app, mark_completed_request).await;
    assert!(completed.completed);

    let clear_request = test::TestRequest::delete()
        .uri("/api/todos/completed")
        .to_request();
    let clear_response = test::call_service(&app, clear_request).await;
    assert_eq!(clear_response.status(), StatusCode::NO_CONTENT);

    let list_request = test::TestRequest::get().uri("/api/todos").to_request();
    let todos: Vec<Todo> = test::call_and_read_body_json(&app, list_request).await;
    assert_eq!(todos.len(), 1);
    assert_eq!(todos[0].id, keep.id);
    assert!(!todos[0].completed);
}

#[actix_web::test]
async fn api_routes_return_json_not_html() {
    let frontend_dir = TempDir::new().expect("frontend dir");
    fs::write(
        frontend_dir.path().join("index.html"),
        "<!doctype html><div id=\"root\"></div>",
    )
    .expect("index");
    let (_temp_dir, state) = setup_state(Some(frontend_dir.path())).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let request = test::TestRequest::get().uri("/api/todos").to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("content-type")
            .and_then(|value| value.to_str().ok()),
        Some("application/json")
    );
    let body = to_bytes(response.into_body()).await.expect("body");
    assert_eq!(body, "[]");
}

#[actix_web::test]
async fn create_and_patch_support_planning_metadata() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let create_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "Plan release".to_owned(),
            priority: TodoPriority::High,
            due_date: Some("2026-04-11".to_owned()),
        })
        .to_request();
    let created: Todo = test::call_and_read_body_json(&app, create_request).await;
    assert_eq!(created.priority, TodoPriority::High);
    assert_eq!(created.due_date.as_deref(), Some("2026-04-11"));

    let update_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", created.id))
        .set_json(UpdateTodoPayload {
            title: None,
            completed: None,
            priority: Some(TodoPriority::Low),
            due_date: NullableDateUpdate::Null,
        })
        .to_request();
    let updated: Todo = test::call_and_read_body_json(&app, update_request).await;
    assert_eq!(updated.priority, TodoPriority::Low);
    assert_eq!(updated.due_date, None);
}

#[actix_web::test]
async fn create_rejects_invalid_due_date_format() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(serde_json::json!({
            "title": "Bad date",
            "priority": "medium",
            "due_date": "2026/04/11"
        }))
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[actix_web::test]
async fn list_orders_by_completion_due_date_priority_and_recency() {
    let (_temp_dir, state) = setup_state(None).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let backlog_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "Backlog".to_owned(),
            priority: TodoPriority::High,
            due_date: None,
        })
        .to_request();
    let backlog: Todo = test::call_and_read_body_json(&app, backlog_request).await;

    let later_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "Later".to_owned(),
            priority: TodoPriority::Low,
            due_date: Some("2026-04-12".to_owned()),
        })
        .to_request();
    let later: Todo = test::call_and_read_body_json(&app, later_request).await;

    let sooner_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "Sooner".to_owned(),
            priority: TodoPriority::Medium,
            due_date: Some("2026-04-11".to_owned()),
        })
        .to_request();
    let sooner: Todo = test::call_and_read_body_json(&app, sooner_request).await;

    let completed_request = test::TestRequest::post()
        .uri("/api/todos")
        .set_json(CreateTodoPayload {
            title: "Completed".to_owned(),
            priority: TodoPriority::High,
            due_date: Some("2026-04-10".to_owned()),
        })
        .to_request();
    let completed: Todo = test::call_and_read_body_json(&app, completed_request).await;

    let mark_completed_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", completed.id))
        .set_json(UpdateTodoPayload {
            title: None,
            completed: Some(true),
            priority: None,
            due_date: NullableDateUpdate::Missing,
        })
        .to_request();
    let _: Todo = test::call_and_read_body_json(&app, mark_completed_request).await;

    let list_request = test::TestRequest::get().uri("/api/todos").to_request();
    let todos: Vec<Todo> = test::call_and_read_body_json(&app, list_request).await;

    assert_eq!(todos[0].id, sooner.id);
    assert_eq!(todos[1].id, later.id);
    assert_eq!(todos[2].id, backlog.id);
    assert_eq!(todos[3].id, completed.id);
}
