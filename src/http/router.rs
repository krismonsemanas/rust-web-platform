use axum::Router;
use tower_http::trace::TraceLayer;

use crate::{app::AppState, routes::api};

pub fn create_router(state: AppState) -> Router {
    api::router()
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
