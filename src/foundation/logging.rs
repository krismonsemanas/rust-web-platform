use std::{error::Error, fmt};

use tracing_subscriber::{EnvFilter, filter::ParseError};

use crate::config::logging::LoggingConfig;

// ==========================================
// LOGGING ERROR
// ==========================================

#[derive(Debug)]
pub enum LoggingError {
    InvalidFilter(ParseError),
    Initialization(Box<dyn Error + Send + Sync>),
}

impl fmt::Display for LoggingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidFilter(_) => {
                write!(f, "Invalid logging filter in RUST_LOG")
            }

            Self::Initialization(_) => {
                write!(f, "Unable to initialize logging subscriber")
            }
        }
    }
}

impl Error for LoggingError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidFilter(error) => Some(error),
            Self::Initialization(error) => Some(error.as_ref()),
        }
    }
}

// ==========================================
// LOGGING INITIALIZATION
// ==========================================

pub fn initialize_logging(config: &LoggingConfig) -> Result<(), LoggingError> {
    let filter = build_filter(config)?;

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .map_err(LoggingError::Initialization)?;

    Ok(())
}

// ==========================================
// LOG FILTER
// ==========================================

fn build_filter(config: &LoggingConfig) -> Result<EnvFilter, LoggingError> {
    EnvFilter::try_new(config.filter.as_str()).map_err(LoggingError::InvalidFilter)
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/foundation/logging.rs");
}
