use axum::{extract::State, http::StatusCode};

use crate::application::AppState;

pub async fn health(State(state): State<AppState>) -> StatusCode {
    tracing::debug!(
        application = %state.name(),
        environment = %state.environment().as_str(),
        "Health check requested"
    );

    StatusCode::OK
}
