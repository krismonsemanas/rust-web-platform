use super::*;
use std::collections::HashMap;

// ==========================================
// TEST CONFIGURATION FACTORY
// ==========================================

const SERVER_VALUES: &[(&str, &str)] = &[
    ("DB_DATABASE", "rust_web_platform"),
    ("DB_USERNAME", "rust_web_platform"),
];

fn make_config(values: &[(&str, &str)]) -> Result<DatabaseConfig, ConfigError> {
    let map: HashMap<String, String> = values
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();

    DatabaseConfig::from_lookup(|key| map.get(key).cloned())
}

// ==========================================
// DATABASE DRIVER
// ==========================================

#[test]
fn test_sqlite_driver() {
    assert_eq!(
        DatabaseDriver::try_from("sqlite").unwrap(),
        DatabaseDriver::Sqlite
    );
}

#[test]
fn test_sqlite_alias() {
    assert_eq!(
        DatabaseDriver::try_from("sqlite3").unwrap(),
        DatabaseDriver::Sqlite
    );
}

#[test]
fn test_mysql_driver() {
    assert_eq!(
        DatabaseDriver::try_from("mysql").unwrap(),
        DatabaseDriver::MySql
    );
}

#[test]
fn test_mariadb_alias() {
    assert_eq!(
        DatabaseDriver::try_from("mariadb").unwrap(),
        DatabaseDriver::MySql
    );
}

#[test]
fn test_postgresql_driver() {
    assert_eq!(
        DatabaseDriver::try_from("postgresql").unwrap(),
        DatabaseDriver::PostgreSql
    );
}

#[test]
fn test_postgresql_aliases() {
    for value in ["postgres", "pgsql"] {
        assert_eq!(
            DatabaseDriver::try_from(value).unwrap(),
            DatabaseDriver::PostgreSql
        );
    }
}

#[test]
fn test_driver_parsing_is_case_insensitive() {
    assert_eq!(
        DatabaseDriver::try_from("POSTGRESQL").unwrap(),
        DatabaseDriver::PostgreSql
    );

    assert_eq!(
        DatabaseDriver::try_from("MySQL").unwrap(),
        DatabaseDriver::MySql
    );

    assert_eq!(
        DatabaseDriver::try_from("SQLite").unwrap(),
        DatabaseDriver::Sqlite
    );
}

#[test]
fn test_driver_parsing_trims_whitespace() {
    assert_eq!(
        DatabaseDriver::try_from("  mysql  ").unwrap(),
        DatabaseDriver::MySql
    );
}

#[test]
fn test_invalid_database_driver() {
    assert!(DatabaseDriver::try_from("mongodb").is_err());
    assert!(DatabaseDriver::try_from("oracle").is_err());
    assert!(DatabaseDriver::try_from("").is_err());
}

#[test]
fn test_driver_canonical_identifiers() {
    assert_eq!(DatabaseDriver::Sqlite.as_str(), "sqlite");
    assert_eq!(DatabaseDriver::MySql.as_str(), "mysql");
    assert_eq!(DatabaseDriver::PostgreSql.as_str(), "postgresql");
}

#[test]
fn test_driver_display() {
    assert_eq!(DatabaseDriver::Sqlite.to_string(), "sqlite");
    assert_eq!(DatabaseDriver::MySql.to_string(), "mysql");
    assert_eq!(DatabaseDriver::PostgreSql.to_string(), "postgresql");
}

// ==========================================
// DEFAULT CONFIGURATION
// ==========================================

#[test]
fn test_default_configuration_uses_postgresql() {
    let config = make_config(SERVER_VALUES).unwrap();

    assert_eq!(config.driver(), DatabaseDriver::PostgreSql);

    match &config.connection {
        DatabaseConnection::PostgreSql(server) => {
            assert_eq!(server.host, "127.0.0.1");
            assert_eq!(server.port, 5432);
            assert_eq!(server.database, "rust_web_platform");
            assert_eq!(server.username, "rust_web_platform");
            assert!(server.password.is_none());
        }
        _ => panic!("Expected PostgreSQL configuration"),
    }

    assert_eq!(config.pool.max_connections, 10);
    assert_eq!(config.pool.min_connections, 1);
    assert_eq!(config.pool.connect_timeout_secs, 5);
}

// ==========================================
// SQLITE CONFIGURATION
// ==========================================

#[test]
fn test_sqlite_connection_uses_database_path() {
    let config = make_config(&[
        ("DB_CONNECTION", "sqlite"),
        ("DB_DATABASE", "storage/database.sqlite"),
    ])
    .unwrap();

    assert_eq!(config.driver(), DatabaseDriver::Sqlite);

    match &config.connection {
        DatabaseConnection::Sqlite { path } => {
            assert_eq!(path, "storage/database.sqlite");
        }
        _ => panic!("Expected SQLite configuration"),
    }
}

#[test]
fn test_sqlite_supports_in_memory_database() {
    let config = make_config(&[("DB_CONNECTION", "sqlite"), ("DB_DATABASE", ":memory:")]).unwrap();

    match &config.connection {
        DatabaseConnection::Sqlite { path } => {
            assert_eq!(path, ":memory:");
        }
        _ => panic!("Expected SQLite configuration"),
    }
}

#[test]
fn test_sqlite_does_not_require_server_credentials() {
    let config = make_config(&[
        ("DB_CONNECTION", "sqlite"),
        ("DB_DATABASE", "storage/database.sqlite"),
    ])
    .unwrap();

    assert_eq!(config.driver(), DatabaseDriver::Sqlite);
    assert_eq!(config.pool.max_connections, 1);
}

// ==========================================
// MYSQL / MARIADB CONFIGURATION
// ==========================================

#[test]
fn test_mysql_configuration() {
    let config = make_config(&[
        ("DB_CONNECTION", "mysql"),
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
    ])
    .unwrap();

    match &config.connection {
        DatabaseConnection::MySql(server) => {
            assert_eq!(server.host, "127.0.0.1");
            assert_eq!(server.port, 3306);
            assert_eq!(server.database, "application");
            assert_eq!(server.username, "admin");
            assert!(server.password.is_none());
        }
        _ => panic!("Expected MySQL configuration"),
    }

    assert_eq!(config.pool.max_connections, 10);
}

#[test]
fn test_mariadb_uses_mysql_configuration() {
    let config = make_config(&[
        ("DB_CONNECTION", "mariadb"),
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
    ])
    .unwrap();

    assert_eq!(config.driver(), DatabaseDriver::MySql);

    assert!(matches!(config.connection, DatabaseConnection::MySql(_)));
}

// ==========================================
// POSTGRESQL CONFIGURATION
// ==========================================

#[test]
fn test_postgresql_configuration() {
    let config = make_config(&[
        ("DB_CONNECTION", "postgresql"),
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
    ])
    .unwrap();

    match &config.connection {
        DatabaseConnection::PostgreSql(server) => {
            assert_eq!(server.host, "127.0.0.1");
            assert_eq!(server.port, 5432);
            assert_eq!(server.database, "application");
            assert_eq!(server.username, "admin");
        }
        _ => panic!("Expected PostgreSQL configuration"),
    }
}

// ==========================================
// REQUIRED CONFIGURATION
// ==========================================

#[test]
fn test_database_name_is_required() {
    let result = make_config(&[("DB_USERNAME", "admin")]);

    assert!(matches!(
        result,
        Err(ConfigError::MissingKey { key: "DB_DATABASE" })
    ));
}

#[test]
fn test_database_name_rejects_empty_value() {
    let result = make_config(&[("DB_DATABASE", "   "), ("DB_USERNAME", "admin")]);

    assert!(result.is_err());
}

#[test]
fn test_server_username_is_required() {
    for driver in ["mysql", "postgresql"] {
        let result = make_config(&[("DB_CONNECTION", driver), ("DB_DATABASE", "application")]);

        assert!(result.is_err());
    }
}

// ==========================================
// CONNECTION SETTINGS
// ==========================================

#[test]
fn test_custom_mysql_connection_settings() {
    let config = make_config(&[
        ("DB_CONNECTION", "mysql"),
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_HOST", "192.168.1.10"),
        ("DB_PORT", "3307"),
    ])
    .unwrap();

    match &config.connection {
        DatabaseConnection::MySql(server) => {
            assert_eq!(server.host, "192.168.1.10");
            assert_eq!(server.port, 3307);
        }
        _ => panic!("Expected MySQL configuration"),
    }
}

#[test]
fn test_invalid_database_port() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_PORT", "invalid"),
    ]);

    assert!(result.is_err());
}

#[test]
fn test_database_port_rejects_zero() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_PORT", "0"),
    ]);

    assert!(result.is_err());
}

#[test]
fn test_database_port_rejects_out_of_range() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_PORT", "65536"),
    ]);

    assert!(result.is_err());
}

#[test]
fn test_database_host_rejects_empty_value() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_HOST", "   "),
    ]);

    assert!(result.is_err());
}

// ==========================================
// CONNECTION POOL
// ==========================================

#[test]
fn test_default_pool_configuration() {
    let config = make_config(SERVER_VALUES).unwrap();

    assert_eq!(config.pool.max_connections, 10);
    assert_eq!(config.pool.min_connections, 1);
    assert_eq!(config.pool.connect_timeout_secs, 5);
}

#[test]
fn test_sqlite_default_pool_configuration() {
    let config = make_config(&[
        ("DB_CONNECTION", "sqlite"),
        ("DB_DATABASE", "storage/database.sqlite"),
    ])
    .unwrap();

    assert_eq!(config.pool.max_connections, 1);
    assert_eq!(config.pool.min_connections, 1);
}

#[test]
fn test_custom_connection_pool() {
    let config = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_MAX_CONNECTIONS", "20"),
        ("DB_MIN_CONNECTIONS", "5"),
        ("DB_CONNECT_TIMEOUT_SECS", "10"),
    ])
    .unwrap();

    assert_eq!(config.pool.max_connections, 20);
    assert_eq!(config.pool.min_connections, 5);
    assert_eq!(config.pool.connect_timeout_secs, 10);
}

#[test]
fn test_max_connections_rejects_zero() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_MAX_CONNECTIONS", "0"),
    ]);

    assert!(result.is_err());
}

#[test]
fn test_min_connections_cannot_exceed_maximum() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_MAX_CONNECTIONS", "5"),
        ("DB_MIN_CONNECTIONS", "10"),
    ]);

    assert!(result.is_err());
}

#[test]
fn test_connection_timeout_rejects_zero() {
    let result = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_CONNECT_TIMEOUT_SECS", "0"),
    ]);

    assert!(result.is_err());
}

// ==========================================
// SECRET SECURITY
// ==========================================

#[test]
fn test_database_password_is_redacted() {
    let config = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_PASSWORD", "super-secret-password"),
    ])
    .unwrap();

    let output = format!("{:?}", config);

    assert!(!output.contains("super-secret-password"));
    assert!(output.contains("REDACTED"));
}

#[test]
fn test_empty_database_password_becomes_none() {
    let config = make_config(&[
        ("DB_DATABASE", "application"),
        ("DB_USERNAME", "admin"),
        ("DB_PASSWORD", ""),
    ])
    .unwrap();

    match &config.connection {
        DatabaseConnection::PostgreSql(server) => {
            assert!(server.password.is_none());
        }
        _ => panic!("Expected PostgreSQL configuration"),
    }
}

#[test]
fn test_sqlite_in_memory_rejects_multiple_connections() {
    let result = make_config(&[
        ("DB_CONNECTION", "sqlite"),
        ("DB_DATABASE", ":memory:"),
        ("DB_MAX_CONNECTIONS", "10"),
    ]);

    assert!(result.is_err());
}
