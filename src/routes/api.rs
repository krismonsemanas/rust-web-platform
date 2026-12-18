use axum::{Router, routing::get};

use crate::app::{
    AppState,
    http::{
        controllers::{health_controller, version_controller},
        error::AppError,
    },
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/version", get(version_controller::version))
        .route("/health", get(health_controller::health))
        .fallback(|| async { AppError::NotFound })
}
