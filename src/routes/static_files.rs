use std::path::{Component, PathBuf};

use actix_files::NamedFile;
use actix_web::{
    Error, HttpRequest,
    error::{ErrorForbidden, ErrorNotFound},
    web::{self, Data, ServiceConfig},
};

use crate::AppState;

pub fn configure(cfg: &mut ServiceConfig) {
    cfg.route("/", web::get().to(serve_frontend))
        .route("/{path:.*}", web::get().to(serve_frontend));
}

async fn serve_frontend(state: Data<AppState>, request: HttpRequest) -> Result<NamedFile, Error> {
    let Some(frontend_dist_dir) = &state.frontend_dist_dir else {
        return Err(ErrorNotFound("Frontend asset serving is disabled."));
    };

    let requested_path = request.path().trim_start_matches('/').to_owned();
    if requested_path == "api" || requested_path.starts_with("api/") {
        return Err(ErrorNotFound("Not found."));
    }

    let relative_path = sanitize_relative_path(&requested_path)?;
    if !relative_path.as_os_str().is_empty() {
        let candidate = frontend_dist_dir.join(&relative_path);
        if candidate.is_file() {
            return NamedFile::open_async(candidate).await.map_err(Error::from);
        }
    }

    NamedFile::open_async(frontend_dist_dir.join("index.html"))
        .await
        .map_err(Error::from)
}

fn sanitize_relative_path(path: &str) -> Result<PathBuf, Error> {
    let path = path.trim_start_matches('/');
    let candidate = PathBuf::from(path);

    if candidate.components().any(|component| {
        matches!(
            component,
            Component::ParentDir | Component::Prefix(_) | Component::RootDir
        )
    }) {
        return Err(ErrorForbidden("Invalid path."));
    }

    Ok(candidate)
}
