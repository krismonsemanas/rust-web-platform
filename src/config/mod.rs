use std::path::PathBuf;

use crate::app::support::ProjectPaths;

mod error;
mod reader;
mod secret;

pub use error::ConfigError;
pub use secret::SecretString;

pub mod app;
pub mod cache;
pub mod database;
pub mod logging;
pub mod session;

// ==========================================
// APPLICATION CONFIGURATION
// ==========================================

#[derive(Debug)]
pub struct Config {
    pub app: app::AppConfig,
    pub database: database::DatabaseConfig,
    pub cache: cache::CacheConfig,
    pub paths: ProjectPaths,
    pub session: session::SessionConfig,
    pub logging: logging::LoggingConfig,
}

impl Config {
    // --------------------------------------
    // Load all configuration from environment
    // --------------------------------------

    pub fn from_env() -> Result<Self, ConfigError> {
        let reader = reader::ConfigReader::from_env();

        Self::from_reader(&reader)
    }

    // --------------------------------------
    // Build configuration using shared reader
    // --------------------------------------

    fn from_reader<F>(reader: &reader::ConfigReader<F>) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let app = app::AppConfig::from_reader(reader)?;
        let database = database::DatabaseConfig::from_reader(reader)?;

        let base_path = reader
            .optional_string("APP_BASE_PATH")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);

        let paths = ProjectPaths::from_base_path(base_path).map_err(|_| {
            ConfigError::InvalidConfiguration {
                message: "Unable to determine project base path",
            }
        })?;

        // Cache depends on the shared project paths.
        let cache = cache::CacheConfig::from_reader(reader, &paths)?;

        let session = session::SessionConfig::from_reader(reader, &paths, app.environment)?;

        let logging = logging::LoggingConfig::from_reader(reader, app.debug)?;

        Ok(Self {
            app,
            database,
            cache,
            paths,
            session,
            logging,
        })
    }

    // --------------------------------------
    // Build configuration from a lookup function
    // --------------------------------------
    pub(crate) fn from_lookup<F>(lookup: F) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let reader = reader::ConfigReader::new(lookup);

        Self::from_reader(&reader)
    }
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/config.rs");
}
