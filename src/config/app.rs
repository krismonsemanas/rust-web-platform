use std::{
    env,
    error::Error,
    fmt::{self, Formatter},
};

//=======================================================
// APPLICATION ENVIRONMENT
//=======================================================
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
            AppEnvironment::Development => "development",
            AppEnvironment::Testing => "testing",
            AppEnvironment::Staging => "staging",
            AppEnvironment::Production => "production",
        }
    }

    fn default_debug(self) -> bool {
        matches!(self, Self::Development | Self::Testing)
    }
}

impl TryFrom<&str> for AppEnvironment {
    type Error = AppConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "development" => Ok(AppEnvironment::Development),
            "testing" => Ok(AppEnvironment::Testing),
            "staging" => Ok(AppEnvironment::Staging),
            "production" => Ok(AppEnvironment::Production),
            _ => Err(AppConfigError::InvalidValue {
                key: "APP_ENV",
                value: value.into(),
            }),
        }
    }
}

//=======================================================
// APP SECRET
//=======================================================
#[derive(Clone)]
pub struct AppSecret(String);

impl AppSecret {
    pub fn expose_secret(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AppSecret {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "AppSecret([REDACTED])")
    }
}

//=======================================================
// APP CONFIGURATION ERROR
//=======================================================
#[derive(Debug)]
pub enum AppConfigError {
    InvalidValue { key: &'static str, value: String },
}

impl fmt::Display for AppConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidValue { key, value } => {
                write!(f, "Invalid value for {key}: {value}")
            }
        }
    }
}

impl Error for AppConfigError {}

//=======================================================
// APP CONFIGURATION
//=======================================================
#[derive(Clone)]
pub struct AppConfig {
    pub name: String,
    pub host: String,
    pub port: u16,
    pub environment: AppEnvironment,
    pub debug: bool,
    pub app_key: Option<AppSecret>,
    pub timezone: String,
    pub locale: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self, AppConfigError> {
        Self::from_lookup(|key| env::var(key).ok())
    }

    fn from_lookup<F>(mut get: F) -> Result<Self, AppConfigError>
    where
        F: FnMut(&str) -> Option<String>,
    {
        let environment_value = get("APP_ENV").unwrap_or_else(|| "development".to_owned());

        let environment = AppEnvironment::try_from(environment_value.as_str())?;

        let port = match get("APP_PORT") {
            Some(value) => parse_port("APP_PORT", &value)?,
            None => 8000,
        };

        let debug = match get("APP_DEBUG") {
            Some(value) => parse_bool_value("APP_DEBUG", &value)?,
            None => environment.default_debug(),
        };

        let app_key = get("APP_KEY")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty() && value != "base64:REPLACE_WITH_GENERATED_SECRET")
            .map(AppSecret);

        Ok(Self {
            name: get("APP_NAME").unwrap_or_else(|| "RustWebPlatform".to_owned()),
            host: get("APP_HOST").unwrap_or_else(|| "127.0.0.1".to_owned()),
            port,
            environment,
            debug,
            app_key,
            timezone: get("APP_TIMEZONE").unwrap_or_else(|| "Asia/Jakarta".to_owned()),
            locale: get("APP_LOCALE").unwrap_or_else(|| "id-ID".to_owned()),
        })
    }
}

fn parse_port(key: &'static str, value: &str) -> Result<u16, AppConfigError> {
    value
        .trim()
        .parse::<u16>()
        .map_err(|_| AppConfigError::InvalidValue {
            key,
            value: value.to_owned(),
        })
}

fn parse_bool_value(key: &'static str, value: &str) -> Result<bool, AppConfigError> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(AppConfigError::InvalidValue {
            key,
            value: value.to_owned(),
        }),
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

#[cfg(test)]
#[path = "../../tests/unit/config/app_config.rs"]
mod tests;
