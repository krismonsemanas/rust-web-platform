use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use rust_web_platform::{
    app::{AppState, infrastructure::persistence::DatabasePool},
    config::app::AppEnvironment,
    http::create_router,
};
use sqlx::sqlite::SqlitePoolOptions;
use tower::ServiceExt;

async fn test_state() -> AppState {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();

    AppState::new(
        "RustWebPlatform Test",
        AppEnvironment::Testing,
        false,
        DatabasePool::Sqlite(pool),
    )
}

#[tokio::test]
async fn health_endpoint_returns_ok() {
    let response = create_router(test_state().await)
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
    let response = create_router(test_state().await)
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

#[tokio::test]
async fn version_endpoint_returns_application_metadata() {
    let response = create_router(test_state().await)
        .oneshot(
            Request::builder()
                .uri("/version")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response.headers().get("content-type").unwrap(),
        "application/json"
    );

    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert_eq!(json["name"], "RustWebPlatform Test");
    assert_eq!(json["environment"], "testing");
    assert_eq!(json["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(json["status"], "running");
}

#[tokio::test]
async fn response_includes_generated_request_id() {
    let response = create_router(test_state().await)
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let request_id = response
        .headers()
        .get("x-request-id")
        .expect("response should include x-request-id")
        .to_str()
        .unwrap();

    assert!(!request_id.is_empty());
}

#[tokio::test]
async fn response_preserves_incoming_request_id() {
    let response = create_router(test_state().await)
        .oneshot(
            Request::builder()
                .uri("/health")
                .header("x-request-id", "request-test-123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response
            .headers()
            .get("x-request-id")
            .unwrap()
            .to_str()
            .unwrap(),
        "request-test-123"
    );
}
