
use super::{
    app::AppEnvironment,
    database::DatabaseConnection,
    reader::ConfigReader,
    Config, ConfigError,
};

use std::collections::HashMap;

fn make_config(values: &[(&str, &str)]) -> Result<Config, ConfigError> {
    let mut map = HashMap::from([
        ("DB_CONNECTION".to_owned(), "sqlite".to_owned()),
        ("DB_DATABASE".to_owned(), ":memory:".to_owned()),
        ("DB_MAX_CONNECTIONS".to_owned(), "1".to_owned()),
    ]);

    for &(key, value) in values {
        map.insert(key.to_owned(), value.to_owned());
    }

    let reader = ConfigReader::new(|key| map.get(key).cloned());

    Config::from_reader(&reader)
}

#[test]
fn test_config_loads_app_and_database_together() {
    let config = make_config(&[
        ("APP_NAME", "RustWebPlatform Test"),
        ("APP_ENV", "testing"),
        ("APP_PORT", "9001"),
    ])
    .unwrap();

    assert_eq!(config.app.name, "RustWebPlatform Test");
    assert_eq!(config.app.port, 9001);
    assert_eq!(config.app.environment, AppEnvironment::Testing);

    match &config.database.connection {
        DatabaseConnection::Sqlite { path } => {
            assert_eq!(path, ":memory:");
        }
        _ => panic!("Expected SQLite configuration"),
    }

    assert_eq!(config.database.pool.max_connections, 1);
}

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
