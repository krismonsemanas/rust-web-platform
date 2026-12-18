use super::AppState;
use crate::config::{Config, app::AppEnvironment};

#[test]
fn test_app_state_stores_application_metadata() {
    let state = AppState::new(
        "RustWebPlatform",
        AppEnvironment::Development,
        true,
    );

    assert_eq!(state.name(), "RustWebPlatform");
    assert_eq!(state.environment(), AppEnvironment::Development);
    assert!(state.is_debug());
}

#[test]
fn test_app_state_clone_shares_metadata() {
    let state = AppState::new(
        "RustWebPlatform",
        AppEnvironment::Production,
        false,
    );

    let cloned = state.clone();

    assert_eq!(cloned.name(), state.name());
    assert_eq!(cloned.environment(), state.environment());
    assert_eq!(cloned.is_debug(), state.is_debug());
}

#[test]

fn test_app_state_initializes_from_config() {
    let config = Config::from_lookup(|key| {
        match key {
            "APP_NAME" => Some("RustWebPlatform Test".to_owned()),
            "APP_ENV" => Some("production".to_owned()),
            "APP_DEBUG" => Some("false".to_owned()),
            "DB_CONNECTION" => Some("sqlite".to_owned()),
            "DB_DATABASE" => Some(":memory:".to_owned()),
            "DB_MAX_CONNECTIONS" => Some("1".to_owned()),
            _ => None,
        }
    })
    .unwrap();

    let state = AppState::from_config(&config.app);

    assert_eq!(state.name(), "RustWebPlatform Test");
    assert_eq!(state.environment(), AppEnvironment::Production);
    assert!(!state.is_debug());
}