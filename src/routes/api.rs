use axum::{Router, routing::get};

use crate::app::{
    AppState,
    http::controllers::{health_controller, root_controller},
};

pub(crate) fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(root_controller::root))
        .route("/health", get(health_controller::health))
}
