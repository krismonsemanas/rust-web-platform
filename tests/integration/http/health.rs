use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use rust_web_platform::{application::AppState, config::app::AppEnvironment, http::create_router};

fn test_state() -> AppState {
    AppState::new("RustWebPlatform Test", AppEnvironment::Testing, false)
}

use tower::ServiceExt;

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let response = create_router(test_state())
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}

#[tokio::test]
async fn unknown_endpoint_returns_not_found() {
    let response = create_router(test_state())
        .oneshot(
            Request::builder()
                .uri("/unknown")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}
