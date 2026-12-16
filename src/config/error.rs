use std::fmt::{self, Display, Formatter};

#[derive(Debug, PartialEq, Eq)]
pub enum ConfigError {
    MissingKey {
        key: &'static str,
    },
    InvalidValue {
        key: &'static str,
        expected: &'static str,
    },
    InvalidConfiguration {
        message: &'static str,
    },
}

impl Display for ConfigError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey { key } => {
                write!(f, "Missing required configuration key: {}", key)
            }
            Self::InvalidValue { key, expected } => {
                write!(
                    f,
                    "Invalid value for configuration key '{}'. Expected: {}",
                    key, expected
                )
            }
            Self::InvalidConfiguration { message } => {
                write!(f, "Invalid configuration: {}", message)
            }
        }
    }
}

impl std::error::Error for ConfigError {}
