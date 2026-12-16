use std::{any::type_name, env, str::FromStr};

use super::error::ConfigError;

// ==========================================
// CONFIGURATION READER
// ==========================================

pub(crate) struct ConfigReader<F = fn(&str) -> Option<String>> {
    lookup: F,
}

// ==========================================
// ENVIRONMENT SOURCE
// ==========================================

fn environment_lookup(key: &str) -> Option<String> {
    env::var(key).ok()
}

impl ConfigReader<fn(&str) -> Option<String>> {
    pub(crate) fn from_env() -> Self {
        Self {
            lookup: environment_lookup,
        }
    }
}

// ==========================================
// CONFIGURATION READER METHODS
// ==========================================

impl<F> ConfigReader<F>
where
    F: Fn(&str) -> Option<String>,
{
    // --------------------------------------
    // Constructor
    // --------------------------------------

    #[cfg(test)]
    pub(crate) fn new(lookup: F) -> Self {
        Self { lookup }
    }

    // --------------------------------------
    // Optional String
    // --------------------------------------

    pub(crate) fn optional_string(&self, key: &'static str) -> Option<String> {
        (self.lookup)(key)
    }

    // --------------------------------------
    // String with Default
    // --------------------------------------

    pub(crate) fn string(&self, key: &'static str, default: &str) -> String {
        self.optional_string(key)
            .unwrap_or_else(|| default.to_owned())
    }

    // --------------------------------------
    // Required String
    // --------------------------------------

    pub(crate) fn required_string(&self, key: &'static str) -> Result<String, ConfigError> {
        let value = self
            .optional_string(key)
            .ok_or(ConfigError::MissingKey { key })?;

        let value = value.trim();

        if value.is_empty() {
            return Err(ConfigError::InvalidValue {
                key,
                expected: "a non-empty string",
            });
        }

        Ok(value.to_owned())
    }

    // --------------------------------------
    // Generic Parser
    // --------------------------------------

    pub(crate) fn parse<T>(&self, key: &'static str, default: T) -> Result<T, ConfigError>
    where
        T: FromStr,
    {
        match self.optional_string(key) {
            Some(value) => value
                .trim()
                .parse::<T>()
                .map_err(|_| ConfigError::InvalidValue {
                    key,
                    expected: type_name::<T>(),
                }),

            None => Ok(default),
        }
    }

    // --------------------------------------
    // Boolean Parser
    // --------------------------------------

    pub(crate) fn boolean(&self, key: &'static str, default: bool) -> Result<bool, ConfigError> {
        let Some(value) = self.optional_string(key) else {
            return Ok(default);
        };

        match value.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Ok(true),

            "false" | "0" | "no" | "off" => Ok(false),

            _ => Err(ConfigError::InvalidValue {
                key,
                expected: "a boolean value",
            }),
        }
    }
}
