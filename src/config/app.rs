use std::fmt;

use super::{ConfigError, SecretString, reader::ConfigReader};

// ==========================================
// APPLICATION ENVIRONMENT
// ==========================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppEnvironment {
    Development,
    Testing,
    Staging,
    Production,
}

impl AppEnvironment {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Development => "development",
            Self::Testing => "testing",
            Self::Staging => "staging",
            Self::Production => "production",
        }
    }

    fn default_debug(self) -> bool {
        matches!(self, Self::Development | Self::Testing)
    }
}

impl TryFrom<&str> for AppEnvironment {
    type Error = ConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "development" => Ok(Self::Development),
            "testing" => Ok(Self::Testing),
            "staging" => Ok(Self::Staging),
            "production" => Ok(Self::Production),

            _ => Err(ConfigError::InvalidValue {
                key: "APP_ENV",
                expected: "development, testing, staging, or production",
            }),
        }
    }
}

// ==========================================
// APPLICATION CONFIGURATION
// ==========================================

pub struct AppConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub environment: AppEnvironment,
    pub debug: bool,
    pub app_key: Option<SecretString>,
    pub timezone: String,
    pub locale: String,
}

impl AppConfig {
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
        let environment_value = reader.string("APP_ENV", "development");

        let environment = AppEnvironment::try_from(environment_value.as_str())?;

        let port: u16 = reader.parse("APP_PORT", 8000)?;

        let debug = reader.boolean("APP_DEBUG", environment.default_debug())?;

        let app_key = reader
            .optional_string("APP_KEY")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty() && value != "base64:REPLACE_WITH_GENERATED_SECRET")
            .map(SecretString::new);

        Ok(Self {
            name: reader.string("APP_NAME", "RustWebPlatform"),
            host: reader.string("APP_HOST", "127.0.0.1"),
            port,
            environment,
            debug,
            app_key,
            timezone: reader.string("APP_TIMEZONE", "Asia/Jakarta"),
            locale: reader.string("APP_LOCALE", "id-ID"),
        })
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
// SAFE DEBUG OUTPUT
// ==========================================

impl fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AppConfig")
            .field("name", &self.name)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("environment", &self.environment)
            .field("debug", &self.debug)
            .field("app_key", &self.app_key)
            .field("timezone", &self.timezone)
            .field("locale", &self.locale)
            .finish()
    }
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/app_config.rs");
}
