use std::fmt;

use super::{ConfigError, SecretString, reader::ConfigReader};

// ==========================================
// DATABASE DRIVER
// ==========================================

/// Supported database drivers.
///
/// MariaDB is compatible with the MySQL configuration variant.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DatabaseDriver {
    Sqlite,
    MySql,
    PostgreSql,
}

impl DatabaseDriver {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sqlite => "sqlite",
            Self::MySql => "mysql",
            Self::PostgreSql => "postgresql",
        }
    }
}

impl TryFrom<&str> for DatabaseDriver {
    type Error = ConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "sqlite" | "sqlite3" => Ok(Self::Sqlite),
            "mysql" | "mariadb" => Ok(Self::MySql),
            "postgresql" | "postgres" | "pgsql" => Ok(Self::PostgreSql),
            _ => Err(ConfigError::InvalidValue {
                key: "DB_CONNECTION",
                expected: "sqlite, mysql, mariadb, or postgresql",
            }),
        }
    }
}

impl fmt::Display for DatabaseDriver {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

// ==========================================
// DATABASE SERVER CONFIGURATION
// ==========================================

#[derive(Debug)]
pub struct DatabaseServerConfig {
    pub host: String,
    pub port: u16,
    pub database: String,
    pub username: String,
    pub password: Option<SecretString>,
}

// ==========================================
// DATABASE CONNECTION
// ==========================================

/// Driver-specific database connection configuration.
#[non_exhaustive]
#[derive(Debug)]
pub enum DatabaseConnection {
    /// SQLite database file or in-memory database.
    Sqlite { path: String },

    /// MySQL or MariaDB connection.
    MySql(DatabaseServerConfig),

    /// PostgreSQL connection.
    PostgreSql(DatabaseServerConfig),
}

// ==========================================
// DATABASE POOL CONFIGURATION
// ==========================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DatabasePoolConfig {
    pub max_connections: u32,
    pub min_connections: u32,
    pub connect_timeout_secs: u64,
}

impl DatabasePoolConfig {
    fn from_reader<F>(reader: &ConfigReader<F>, driver: DatabaseDriver) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        // SQLite defaults to one connection.
        // Server databases default to ten connections.
        let default_max_connections = match driver {
            DatabaseDriver::Sqlite => 1,
            DatabaseDriver::MySql | DatabaseDriver::PostgreSql => 10,
        };

        let config = Self {
            max_connections: reader.parse("DB_MAX_CONNECTIONS", default_max_connections)?,
            min_connections: reader.parse("DB_MIN_CONNECTIONS", 1)?,
            connect_timeout_secs: reader.parse("DB_CONNECT_TIMEOUT_SECS", 5)?,
        };

        if config.max_connections == 0 {
            return Err(ConfigError::InvalidConfiguration {
                message: "DB_MAX_CONNECTIONS must be greater than zero",
            });
        }

        if config.min_connections > config.max_connections {
            return Err(ConfigError::InvalidConfiguration {
                message: "DB_MIN_CONNECTIONS cannot exceed DB_MAX_CONNECTIONS",
            });
        }

        if config.connect_timeout_secs == 0 {
            return Err(ConfigError::InvalidConfiguration {
                message: "DB_CONNECT_TIMEOUT_SECS must be greater than zero",
            });
        }

        Ok(config)
    }
}

// ==========================================
// DATABASE CONFIGURATION
// ==========================================

#[derive(Debug)]
pub struct DatabaseConfig {
    pub connection: DatabaseConnection,
    pub pool: DatabasePoolConfig,
}

impl DatabaseConfig {
    // --------------------------------------
    // Load from system environment
    // --------------------------------------

    pub fn from_env() -> Result<Self, ConfigError> {
        let reader = ConfigReader::from_env();

        Self::from_reader(&reader)
    }

    // --------------------------------------
    // Build configuration from reader
    // --------------------------------------

    pub(super) fn from_reader<F>(reader: &ConfigReader<F>) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let driver_value = reader.string("DB_CONNECTION", "postgresql");

        let driver = DatabaseDriver::try_from(driver_value.as_str())?;

        let database = reader.required_string("DB_DATABASE")?;

        let connection = match driver {
            DatabaseDriver::Sqlite => DatabaseConnection::Sqlite { path: database },

            DatabaseDriver::MySql => {
                DatabaseConnection::MySql(read_server_config(reader, database, 3306)?)
            }

            DatabaseDriver::PostgreSql => {
                DatabaseConnection::PostgreSql(read_server_config(reader, database, 5432)?)
            }
        };

        let pool = DatabasePoolConfig::from_reader(reader, driver)?;

        // ======================================
        // SQLITE IN-MEMORY VALIDATION
        // ======================================

        if matches!(
            &connection,
            DatabaseConnection::Sqlite { path } if path == ":memory:"
        ) && pool.max_connections != 1
        {
            return Err(ConfigError::InvalidConfiguration {
                message: "SQLite in-memory databases require DB_MAX_CONNECTIONS=1",
            });
        }

        Ok(Self { connection, pool })
    }

    // --------------------------------------
    // Resolve configured driver
    // --------------------------------------

    pub fn driver(&self) -> DatabaseDriver {
        match &self.connection {
            DatabaseConnection::Sqlite { .. } => DatabaseDriver::Sqlite,
            DatabaseConnection::MySql(_) => DatabaseDriver::MySql,
            DatabaseConnection::PostgreSql(_) => DatabaseDriver::PostgreSql,
        }
    }

    // --------------------------------------
    // Test-only dependency injection
    // --------------------------------------

    #[cfg(test)]
    fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let reader = ConfigReader::new(lookup);

        Self::from_reader(&reader)
    }
}

// ==========================================
// DATABASE SERVER READER
// ==========================================

fn read_server_config<F>(
    reader: &ConfigReader<F>,
    database: String,
    default_port: u16,
) -> Result<DatabaseServerConfig, ConfigError>
where
    F: Fn(&str) -> Option<String>,
{
    let host = reader.string("DB_HOST", "127.0.0.1");

    let host = host.trim();

    if host.is_empty() {
        return Err(ConfigError::InvalidValue {
            key: "DB_HOST",
            expected: "a non-empty hostname or IP address",
        });
    }

    let port: u16 = reader.parse("DB_PORT", default_port)?;

    if port == 0 {
        return Err(ConfigError::InvalidValue {
            key: "DB_PORT",
            expected: "a TCP port between 1 and 65535",
        });
    }

    let username = reader.required_string("DB_USERNAME")?;

    let password = reader
        .optional_string("DB_PASSWORD")
        .filter(|value| !value.is_empty())
        .map(SecretString::new);

    Ok(DatabaseServerConfig {
        host: host.to_owned(),
        port,
        database,
        username,
        password,
    })
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/database_config.rs");
}
