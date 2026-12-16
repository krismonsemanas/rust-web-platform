mod error;
mod reader;
mod secret;

pub use error::ConfigError;
pub use secret::SecretString;

pub mod app;
pub mod cache;
pub mod database;
pub mod session;

// ==========================================
// APPLICATION CONFIGURATION
// ==========================================

#[derive(Debug)]
pub struct Config {
    pub app: app::AppConfig,
    pub database: database::DatabaseConfig,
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
        Ok(Self {
            app: app::AppConfig::from_reader(reader)?,
            database: database::DatabaseConfig::from_reader(reader)?,
        })
    }
}

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/config.rs");
}
