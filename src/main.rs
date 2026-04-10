use actix_web::{App, HttpServer, middleware::Logger, web};
use anyhow::Result;
use todo_app::{AppState, config::AppConfig, db, routes};

#[actix_web::main]
async fn main() -> Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));

    let config = AppConfig::from_env()?;
    let pool = db::create_pool(&config.database_url).await?;
    db::run_migrations(&pool).await?;

    let state = web::Data::new(AppState {
        pool,
        frontend_dist_dir: config
            .serve_frontend
            .then_some(config.frontend_dist_dir.clone()),
    });

    log::info!("Starting server on {}", config.bind_address);

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(state.clone())
            .service(
                web::scope("/api")
                    .configure(routes::todos::configure)
                    .configure(routes::history::configure),
            )
            .configure(routes::static_files::configure)
    })
    .bind(&config.bind_address)?
    .run()
    .await?;

    Ok(())
}
