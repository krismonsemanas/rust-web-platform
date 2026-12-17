
use super::{
    app::AppEnvironment,
    cache::CacheDriver,
    database::DatabaseConnection,
    Config,
    ConfigError,
};

use std::{collections::HashMap, time::Duration};

// ==========================================
// TEST CONFIGURATION HELPER
// ==========================================

fn make_config(values: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let mut map = HashMap::from([
        ("DB_CONNECTION".to_owned(), "sqlite".to_owned()),
        ("DB_DATABASE".to_owned(), ":memory:".to_owned()),
        ("DB_MAX_CONNECTIONS".to_owned(), "1".to_owned()),
    ]);

    for &(key, value) in values {
        map.insert(key.to_owned(), value.to_owned());
    }

    let reader = super::reader::ConfigReader::new(|key| {
        map.get(key).cloned()
    });

    Config::from_reader(&reader)
}

// ==========================================
// APPLICATION + DATABASE + CACHE
// ==========================================

#[test]
fn test_config_loads_all_configuration_together() {
    let config = make_config(&[
        ("APP_NAME", "RustWebPlatform Test"),
        ("APP_ENV", "testing"),
        ("APP_PORT", "9001"),
    ])
    .unwrap();

    // Application
    assert_eq!(config.app.name, "RustWebPlatform Test");
    assert_eq!(config.app.port, 9001);
    assert_eq!(config.app.environment, AppEnvironment::Testing);

    // Database
    match &config.database.connection {
        DatabaseConnection::Sqlite { path } => {
            assert_eq!(path, ":memory:");
        }
        _ => panic!("Expected SQLite configuration"),
    }

    assert_eq!(config.database.pool.max_connections, 1);

    // Cache
    assert_eq!(config.cache.driver, CacheDriver::File);
    assert_eq!(config.cache.path, config.paths.cache_path());
    assert_eq!(config.cache.prefix, "rust_web_platform");
    assert_eq!(
        config.cache.default_ttl,
        Duration::from_secs(3600)
    );
}

// ==========================================
// CUSTOM CACHE CONFIGURATION
// ==========================================

#[test]
fn test_config_loads_custom_cache_configuration() {
    let config = make_config(&[
        ("APP_BASE_PATH", "workspace"),
        ("CACHE_DRIVER", "memory"),
        ("CACHE_PATH", "custom/cache"),
        ("CACHE_PREFIX", "my_application"),
        ("CACHE_TTL", "120"),
    ])
    .unwrap();

    assert_eq!(config.cache.driver, CacheDriver::Memory);
    assert_eq!(
        config.cache.path,
        config.paths.resolve("custom/cache")
    );
    assert_eq!(config.cache.prefix, "my_application");
    assert_eq!(
        config.cache.default_ttl,
        Duration::from_secs(120)
    );
}

// ==========================================
// ERROR PROPAGATION
// ==========================================

#[test]
fn test_config_propagates_application_errors() {
    let result = make_config(&[("APP_PORT", "invalid")]);

    assert!(result.is_err());
}

#[test]
fn test_config_propagates_database_errors() {
    let result = make_config(&[("DB_CONNECTION", "oracle")]);

    assert!(result.is_err());
}

#[test]
fn test_config_propagates_invalid_cache_driver() {
    let result = make_config(&[("CACHE_DRIVER", "redis")]);

    assert!(result.is_err());
}

#[test]
fn test_config_propagates_invalid_cache_ttl() {
    let result = make_config(&[("CACHE_TTL", "invalid")]);

    assert!(result.is_err());
}

#[test]
fn test_config_propagates_invalid_cache_prefix() {
    let result = make_config(&[("CACHE_PREFIX", "   ")]);

    assert!(result.is_err());
}

// ==========================================
// PROJECT PATH INTEGRATION
// ==========================================

#[test]
fn test_config_defaults_project_base_path_to_current_directory() {
    let config = make_config(&[]).unwrap();

    let current_dir = std::env::current_dir().unwrap();

    assert_eq!(
        config.paths.base_path(),
        current_dir.as_path()
    );

    assert_eq!(
        config.cache.path,
        config.paths.cache_path()
    );
}

#[test]
fn test_config_resolves_project_base_path_from_shared_reader() {
    let config = make_config(&[
        ("APP_BASE_PATH", "workspace"),
    ])
    .unwrap();

    let expected = std::env::current_dir()
        .unwrap()
        .join("workspace");

    assert_eq!(
        config.paths.base_path(),
        expected.as_path()
    );

    assert_eq!(
        config.cache.path,
        config.paths.cache_path()
    );
}


// ==========================================
// SESSION CONFIGURATION INTEGRATION
// ==========================================

#[test]
fn test_config_loads_default_session_configuration() {
    let config = make_config(&[]).unwrap();

    assert_eq!(
        config.session.driver,
        super::session::SessionDriver::File
    );
    assert_eq!(config.session.path, config.paths.sessions_path());
    assert_eq!(
        config.session.lifetime,
        Duration::from_secs(7200)
    );
    assert!(config.session.cookie.http_only);
}

#[test]
fn test_config_session_uses_application_environment() {
    let config = make_config(&[
        ("APP_ENV", "production"),
    ])
    .unwrap();

    assert!(config.session.cookie.secure);
}

#[test]
fn test_config_session_uses_shared_project_paths() {
    let config = make_config(&[
        ("APP_BASE_PATH", "workspace"),
        ("SESSION_PATH", "custom/sessions"),
    ])
    .unwrap();

    let expected = std::env::current_dir()
        .unwrap()
        .join("workspace")
        .join("custom/sessions");

    assert_eq!(config.session.path, expected);
}

#[test]
fn test_config_propagates_session_security_errors() {
    let result = make_config(&[
        ("SESSION_COOKIE_SAME_SITE", "none"),
        ("SESSION_COOKIE_SECURE", "false"),
    ]);

    assert!(matches!(
        result,
        Err(ConfigError::InvalidConfiguration { .. })
    ));
}

#[test]
fn test_config_loads_logging_from_shared_reader() {
    let config = make_config(&[
        ("RUST_LOG", "warn"),
    ])
    .unwrap();

    assert_eq!(config.logging.filter, "warn");
}