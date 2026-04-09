use std::{fs, path::Path};

use actix_web::{App, body::to_bytes, http::StatusCode, test, web};
use tempfile::TempDir;
use todo_app::{
    AppState, config, db,
    models::{CreateTodoPayload, Todo, UpdateTodoPayload},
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
        .set_json(CreateTodoPayload {
            title: "Write tests".to_owned(),
        })
        .to_request();
    let created: Todo = test::call_and_read_body_json(&first_app, create_request).await;
    assert_eq!(created.title, "Write tests");
    assert!(!created.completed);

    let update_request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", created.id))
        .set_json(UpdateTodoPayload {
            title: Some("Write better tests".to_owned()),
            completed: Some(true),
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
        .set_json(CreateTodoPayload {
            title: "Keep me".to_owned(),
        })
        .to_request();
    let created: Todo = test::call_and_read_body_json(&app, create_request).await;

    let request = test::TestRequest::patch()
        .uri(&format!("/api/todos/{}", created.id))
        .set_json(UpdateTodoPayload {
            title: Some("   ".to_owned()),
            completed: None,
        })
        .to_request();
    let response = test::call_service(&app, request).await;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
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
