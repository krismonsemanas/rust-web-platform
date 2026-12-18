use super::AppState;
use crate::{
    app::infrastructure::persistence::DatabasePool,
    config::app::{AppConfig, AppEnvironment},
};
use sqlx::sqlite::SqlitePoolOptions;

async fn test_database_pool() -> DatabasePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();

    DatabasePool::Sqlite(pool)
}

fn test_app_config() -> AppConfig {
    AppConfig {
        name: "RustWebPlatform Test".to_owned(),
        host: "127.0.0.1".to_owned(),
        port: 8000,
        environment: AppEnvironment::Testing,
        debug: false,
        app_key: None,
        timezone: "Asia/Jakarta".to_owned(),
        locale: "id-ID".to_owned(),
    }
}

#[tokio::test]
async fn test_app_state_stores_application_metadata() {
    let state = AppState::new(
        "RustWebPlatform Test",
        AppEnvironment::Testing,
        true,
        test_database_pool().await,
    );

    assert_eq!(state.name(), "RustWebPlatform Test");
    assert_eq!(state.environment(), AppEnvironment::Testing);
    assert!(state.is_debug());
    assert!(matches!(state.database(), DatabasePool::Sqlite(_)));
}

#[tokio::test]
async fn test_app_state_clone_shares_metadata() {
    let state = AppState::new(
        "RustWebPlatform Test",
        AppEnvironment::Testing,
        false,
        test_database_pool().await,
    );

    let cloned = state.clone();

    assert!(std::ptr::eq(state.name(), cloned.name()));
    assert!(std::ptr::eq(state.database(), cloned.database()));
    assert_eq!(cloned.environment(), AppEnvironment::Testing);
    assert!(!cloned.is_debug());
}

#[tokio::test]
async fn test_app_state_initializes_from_config() {
    let config = test_app_config();
    let state = AppState::from_config(&config, test_database_pool().await);

    assert_eq!(state.name(), config.name);
    assert_eq!(state.environment(), config.environment);
    assert_eq!(state.is_debug(), config.debug);
    assert!(matches!(state.database(), DatabasePool::Sqlite(_)));
}