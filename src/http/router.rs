use axum::{Router, routing::get};
use tower_http::trace::TraceLayer;

use super::handlers::health;

pub fn create_router() -> Router {
    Router::new()
        .route("/health", get(health::health))
        .layer(TraceLayer::new_for_http())
}
