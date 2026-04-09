use std::{env, path::PathBuf};

use anyhow::{Context, Result, bail};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppConfig {
    pub bind_address: String,
    pub database_url: String,
    pub serve_frontend: bool,
    pub frontend_dist_dir: PathBuf,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let bind_address =
            env::var("APP_BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".to_owned());
        let database_url = env::var("APP_DATABASE_URL").unwrap_or_else(|_| {
            let db_path = env::var("APP_DB_PATH").unwrap_or_else(|_| "todo.db".to_owned());
            format_sqlite_url(&db_path)
        });
        let serve_frontend = match env::var("SERVE_FRONTEND") {
            Ok(value) => parse_bool(&value)?,
            Err(env::VarError::NotPresent) => true,
            Err(error) => return Err(error).context("failed to read SERVE_FRONTEND"),
        };
        let frontend_dist_dir = env::var("FRONTEND_DIST_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("frontend/dist"));

        Self::new(
            bind_address,
            database_url,
            serve_frontend,
            frontend_dist_dir,
        )
    }

    pub fn new(
        bind_address: String,
        database_url: String,
        serve_frontend: bool,
        frontend_dist_dir: PathBuf,
    ) -> Result<Self> {
        if bind_address.trim().is_empty() {
            bail!("APP_BIND_ADDRESS cannot be empty");
        }

        if database_url.trim().is_empty() {
            bail!("APP_DATABASE_URL cannot be empty");
        }

        if serve_frontend {
            let index_path = frontend_dist_dir.join("index.html");
            if !index_path.is_file() {
                bail!(
                    "Frontend bundle not found at {}. Build the frontend first or set SERVE_FRONTEND=0 for API-only development.",
                    index_path.display()
                );
            }
        }

        Ok(Self {
            bind_address,
            database_url,
            serve_frontend,
            frontend_dist_dir,
        })
    }
}

fn parse_bool(value: &str) -> Result<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        _ => bail!("Invalid boolean value: {value}"),
    }
}

fn format_sqlite_url(path: &str) -> String {
    if path.starts_with("sqlite:") {
        path.to_owned()
    } else {
        format!("sqlite://{path}")
    }
}

pub fn sqlite_url_for_path(path: &std::path::Path) -> Result<String> {
    let path = path
        .to_str()
        .context("sqlite path contains invalid unicode")?;
    Ok(format_sqlite_url(path))
}
