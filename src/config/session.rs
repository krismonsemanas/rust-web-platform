use std::{path::PathBuf, time::Duration};

use crate::app::support::ProjectPaths;

use super::{ConfigError, app::AppEnvironment, reader::ConfigReader};

// ==========================================
// SESSION DRIVER
// ==========================================
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionDriver {
    File,
    Memory,
}

impl SessionDriver {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Memory => "memory",
        }
    }
}

impl TryFrom<&str> for SessionDriver {
    type Error = ConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "file" => Ok(Self::File),
            "memory" => Ok(Self::Memory),
            _ => Err(ConfigError::InvalidValue {
                key: "SESSION_DRIVER",
                expected: "file or memory",
            }),
        }
    }
}

// ==========================================
// COOKIE SAMESITE
// ==========================================
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CookieSameSite {
    Strict,
    Lax,
    None,
}

impl CookieSameSite {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Strict => "strict",
            Self::Lax => "lax",
            Self::None => "none",
        }
    }
}

impl TryFrom<&str> for CookieSameSite {
    type Error = ConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "strict" => Ok(Self::Strict),
            "lax" => Ok(Self::Lax),
            "none" => Ok(Self::None),
            _ => Err(ConfigError::InvalidValue {
                key: "SESSION_COOKIE_SAME_SITE",
                expected: "strict, lax, or none",
            }),
        }
    }
}

// ==========================================
// SESSION COOKIE CONFIGURATION
// ==========================================
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionCookieConfig {
    pub name: String,
    pub path: String,
    pub domain: Option<String>,
    pub secure: bool,
    pub http_only: bool,
    pub same_site: CookieSameSite,
}

// ==========================================
// SESSION CONFIGURATION
// ==========================================
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionConfig {
    pub driver: SessionDriver,
    pub lifetime: Duration,
    pub path: PathBuf,
    pub cookie: SessionCookieConfig,
}

impl SessionConfig {
    pub(crate) fn from_reader<F>(
        reader: &ConfigReader<F>,
        paths: &ProjectPaths,
        environment: AppEnvironment,
    ) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let driver_value = reader.string("SESSION_DRIVER", "file");
        let driver = SessionDriver::try_from(driver_value.as_str())?;

        let lifetime_seconds: u64 = reader.parse("SESSION_LIFETIME", 7200)?;

        if lifetime_seconds == 0 {
            return Err(ConfigError::InvalidValue {
                key: "SESSION_LIFETIME",
                expected: "a positive number of seconds",
            });
        }

        let path = reader
            .optional_string("SESSION_PATH")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|value| paths.resolve(value))
            .unwrap_or_else(|| paths.sessions_path());

        // Cookie name
        let name = reader
            .string("SESSION_COOKIE_NAME", "rust_web_platform_session")
            .trim()
            .to_owned();

        if !is_valid_cookie_name(&name) {
            return Err(ConfigError::InvalidValue {
                key: "SESSION_COOKIE_NAME",
                expected: "a valid HTTP cookie token",
            });
        }

        // Cookie path
        let cookie_path = reader.string("SESSION_COOKIE_PATH", "/").trim().to_owned();

        if !is_valid_cookie_path(&cookie_path) {
            return Err(ConfigError::InvalidValue {
                key: "SESSION_COOKIE_PATH",
                expected: "an absolute path beginning with '/'",
            });
        }

        // Cookie domain
        let domain = reader
            .optional_string("SESSION_COOKIE_DOMAIN")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());

        if domain
            .as_deref()
            .is_some_and(|value| !is_valid_cookie_domain(value))
        {
            return Err(ConfigError::InvalidValue {
                key: "SESSION_COOKIE_DOMAIN",
                expected: "a valid ASCII cookie domain",
            });
        }

        // Secure defaults for staging and production.
        let secure_default = matches!(
            environment,
            AppEnvironment::Staging | AppEnvironment::Production
        );

        let secure = reader.boolean("SESSION_COOKIE_SECURE", secure_default)?;

        let http_only = reader.boolean("SESSION_COOKIE_HTTP_ONLY", true)?;

        let same_site_value = reader.string("SESSION_COOKIE_SAME_SITE", "lax");

        let same_site = CookieSameSite::try_from(same_site_value.as_str())?;

        // SameSite=None requires Secure.
        if same_site == CookieSameSite::None && !secure {
            return Err(ConfigError::InvalidConfiguration {
                message: "SameSite=None requires SESSION_COOKIE_SECURE=true",
            });
        }

        Ok(Self {
            driver,
            lifetime: Duration::from_secs(lifetime_seconds),
            path,
            cookie: SessionCookieConfig {
                name,
                path: cookie_path,
                domain,
                secure,
                http_only,
                same_site,
            },
        })
    }
}

// ==========================================
// COOKIE VALIDATION
// ==========================================

fn is_valid_cookie_name(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_`|~".contains(&byte))
}

fn is_valid_cookie_path(value: &str) -> bool {
    value.starts_with('/')
        && value.is_ascii()
        && !value
            .bytes()
            .any(|byte| byte.is_ascii_control() || byte == b';')
}

fn is_valid_cookie_domain(value: &str) -> bool {
    let value = value.strip_prefix('.').unwrap_or(value);

    !value.is_empty()
        && value.is_ascii()
        && value.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.starts_with(|c: char| c.is_ascii_alphanumeric())
                && label.ends_with(|c: char| c.is_ascii_alphanumeric())
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/session_config.rs");
}
