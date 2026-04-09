use std::fs;

use actix_web::{App, http::StatusCode, test, web};
use tempfile::TempDir;
use todo_app::{AppState, config::AppConfig, db, routes};

async fn setup_state(frontend_dir: &std::path::Path) -> (TempDir, web::Data<AppState>) {
    let temp_dir = TempDir::new().expect("temp dir");
    let database_url = todo_app::config::sqlite_url_for_path(&temp_dir.path().join("test.db"))
        .expect("sqlite url");
    let pool = db::create_pool(&database_url).await.expect("pool");
    db::run_migrations(&pool).await.expect("migrations");

    let state = web::Data::new(AppState {
        pool,
        frontend_dist_dir: Some(frontend_dir.to_path_buf()),
    });

    (temp_dir, state)
}

#[actix_web::test]
async fn config_fails_when_frontend_bundle_is_missing() {
    let temp_dir = TempDir::new().expect("temp dir");
    let result = AppConfig::new(
        "127.0.0.1:8080".to_owned(),
        "sqlite://todo.db".to_owned(),
        true,
        temp_dir.path().join("missing-dist"),
    );

    let error = result.expect_err("config should fail");
    assert!(error.to_string().contains("Frontend bundle not found"));
}

#[actix_web::test]
async fn root_and_assets_are_served_from_frontend_dist() {
    let frontend_dir = TempDir::new().expect("frontend dir");
    fs::create_dir_all(frontend_dir.path().join("assets")).expect("assets dir");
    fs::write(
        frontend_dir.path().join("index.html"),
        "<!doctype html><html><body><div id=\"root\"></div></body></html>",
    )
    .expect("index");
    fs::write(
        frontend_dir.path().join("assets/app.js"),
        "console.log('todo');",
    )
    .expect("asset");

    let (_temp_dir, state) = setup_state(frontend_dir.path()).await;
    let app = test::init_service(
        App::new()
            .app_data(state)
            .service(web::scope("/api").configure(routes::todos::configure))
            .configure(routes::static_files::configure),
    )
    .await;

    let root_request = test::TestRequest::get().uri("/").to_request();
    let root_response = test::call_service(&app, root_request).await;
    assert_eq!(root_response.status(), StatusCode::OK);

    let asset_request = test::TestRequest::get().uri("/assets/app.js").to_request();
    let asset_response = test::call_service(&app, asset_request).await;
    assert_eq!(asset_response.status(), StatusCode::OK);

    let api_prefix_request = test::TestRequest::get().uri("/api").to_request();
    let api_prefix_response = test::call_service(&app, api_prefix_request).await;
    assert_eq!(api_prefix_response.status(), StatusCode::NOT_FOUND);

    let spa_request = test::TestRequest::get()
        .uri("/some/future/route")
        .to_request();
    let spa_response = test::call_service(&app, spa_request).await;
    assert_eq!(spa_response.status(), StatusCode::OK);
}
