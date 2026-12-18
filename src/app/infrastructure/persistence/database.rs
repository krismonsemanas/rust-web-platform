use std::time::Duration;

use sqlx::{
    MySqlPool, PgPool, SqlitePool,
    mysql::{MySqlConnectOptions, MySqlPoolOptions},
    postgres::{PgConnectOptions, PgPoolOptions},
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

use crate::{
    app::support::ProjectPaths,
    config::database::{DatabaseConfig, DatabaseConnection},
};

#[derive(Clone)]
pub enum DatabasePool {
    Sqlite(SqlitePool),
    MySql(MySqlPool),
    PostgreSql(PgPool),
}

impl DatabasePool {
    pub async fn connect(
        config: &DatabaseConfig,
        paths: &ProjectPaths,
    ) -> Result<Self, sqlx::Error> {
        let timeout = Duration::from_secs(config.pool.connect_timeout_secs);

        match &config.connection {
            DatabaseConnection::Sqlite { path } => {
                let options = if path == ":memory:" {
                    SqliteConnectOptions::new().in_memory(true)
                } else {
                    SqliteConnectOptions::new()
                        .filename(paths.resolve(path))
                        .create_if_missing(true)
                };

                let pool = SqlitePoolOptions::new()
                    .max_connections(config.pool.max_connections)
                    .min_connections(config.pool.min_connections)
                    .acquire_timeout(timeout)
                    .connect_with(options)
                    .await?;

                Ok(Self::Sqlite(pool))
            }

            DatabaseConnection::MySql(server) => {
                let mut options = MySqlConnectOptions::new()
                    .host(&server.host)
                    .port(server.port)
                    .username(&server.username)
                    .database(&server.database);

                if let Some(password) = &server.password {
                    options = options.password(password.expose_secret());
                }

                let pool = MySqlPoolOptions::new()
                    .max_connections(config.pool.max_connections)
                    .min_connections(config.pool.min_connections)
                    .acquire_timeout(timeout)
                    .connect_with(options)
                    .await?;

                Ok(Self::MySql(pool))
            }

            DatabaseConnection::PostgreSql(server) => {
                let mut options = PgConnectOptions::new()
                    .host(&server.host)
                    .port(server.port)
                    .username(&server.username)
                    .database(&server.database);

                if let Some(password) = &server.password {
                    options = options.password(password.expose_secret());
                }

                let pool = PgPoolOptions::new()
                    .max_connections(config.pool.max_connections)
                    .min_connections(config.pool.min_connections)
                    .acquire_timeout(timeout)
                    .connect_with(options)
                    .await?;

                Ok(Self::PostgreSql(pool))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/app/infrastructure/persistence/database_pool.rs");
}
