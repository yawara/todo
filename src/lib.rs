use std::path::PathBuf;

use sqlx::SqlitePool;

pub mod config;
pub mod db;
pub mod models;
pub mod routes;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub frontend_dist_dir: Option<PathBuf>,
}
