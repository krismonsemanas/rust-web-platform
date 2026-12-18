use std::{path::PathBuf, time::Duration};

use crate::app::support::ProjectPaths;

use super::{ConfigError, reader::ConfigReader};

// ==========================================
// CACHE DRIVER
// ==========================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CacheDriver {
    File,
    Memory,
}

impl CacheDriver {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Memory => "memory",
        }
    }
}

impl TryFrom<&str> for CacheDriver {
    type Error = ConfigError;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value.trim().to_ascii_lowercase().as_str() {
            "file" => Ok(Self::File),
            "memory" => Ok(Self::Memory),
            _ => Err(ConfigError::InvalidValue {
                key: "CACHE_DRIVER",
                expected: "file or memory",
            }),
        }
    }
}

// ==========================================
// CACHE CONFIGURATION
// ==========================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheConfig {
    pub driver: CacheDriver,
    pub path: PathBuf,
    pub prefix: String,
    pub default_ttl: Duration,
}

impl CacheConfig {
    pub(crate) fn from_reader<F>(
        reader: &ConfigReader<F>,
        paths: &ProjectPaths,
    ) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let driver_value = reader.string("CACHE_DRIVER", "file");
        let driver = CacheDriver::try_from(driver_value.as_str())?;

        let path = reader
            .optional_string("CACHE_PATH")
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .map(|value| paths.resolve(value))
            .unwrap_or_else(|| paths.cache_path());

        let prefix = reader.string("CACHE_PREFIX", "rust_web_platform");
        let prefix = prefix.trim().to_owned();

        if prefix.is_empty() {
            return Err(ConfigError::InvalidValue {
                key: "CACHE_PREFIX",
                expected: "a non-empty string",
            });
        }

        let ttl_seconds: u64 = reader.parse("CACHE_TTL", 3600)?;

        if ttl_seconds == 0 {
            return Err(ConfigError::InvalidValue {
                key: "CACHE_TTL",
                expected: "a positive number of seconds",
            });
        }

        Ok(Self {
            driver,
            path,
            prefix,
            default_ttl: Duration::from_secs(ttl_seconds),
        })
    }
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/cache_config.rs");
}
