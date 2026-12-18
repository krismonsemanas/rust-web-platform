use axum::{Json, extract::State};
use serde::Serialize;

use crate::application::AppState;

#[derive(Serialize)]
pub struct ApplicationMetaData {
    name: String,
    environment: String,
    version: &'static str,
    status: &'static str,
}

pub async fn root(State(state): State<AppState>) -> Json<ApplicationMetaData> {
    Json(ApplicationMetaData {
        name: state.name().to_owned(),
        environment: state.environment().as_str().to_owned(),
        version: state.version(),
        status: "running",
    })
}
