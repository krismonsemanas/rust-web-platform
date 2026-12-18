use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use crate::application::AppState;

use super::handlers::health;

pub fn create_router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
