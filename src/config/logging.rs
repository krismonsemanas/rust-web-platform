use super::{ConfigError, reader::ConfigReader};

// ==========================================
// LOGGING CONFIGURATION
// ==========================================

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoggingConfig {
    pub filter: String,
}

impl LoggingConfig {
    pub(crate) fn from_reader<F>(reader: &ConfigReader<F>, debug: bool) -> Result<Self, ConfigError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let default_filter = if debug {
            "info,rust_web_platform=debug,tower_http=debug"
        } else {
            "info"
        };

        let filter = reader.string("RUST_LOG", default_filter).trim().to_owned();

        if filter.is_empty() {
            return Err(ConfigError::InvalidValue {
                key: "RUST_LOG",
                expected: "a non-empty log filter",
            });
        }

        Ok(Self { filter })
    }
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/config/logging_config.rs");
}
