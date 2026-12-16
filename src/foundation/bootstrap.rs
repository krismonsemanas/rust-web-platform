use std::{collections::HashMap, env, error::Error, fmt, io::ErrorKind, path::Path};

use crate::config::{Config, ConfigError};

// ==========================================
// BOOTSTRAP ERROR
// ==========================================
#[derive(Debug)]
pub enum BootstrapError {
    EnvironmentFile,
    Configuration(ConfigError),
}

impl fmt::Display for BootstrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EnvironmentFile => {
                write!(f, "Unable to read or parse the .env file")
            }
            Self::Configuration(error) => {
                write!(f, "Invalid application configuration: {error}")
            }
        }
    }
}

impl From<ConfigError> for BootstrapError {
    fn from(error: ConfigError) -> Self {
        Self::Configuration(error)
    }
}

impl Error for BootstrapError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::EnvironmentFile => None,
            Self::Configuration(error) => Some(error),
        }
    }
}

// ==========================================
// APPLICATION BOOTSTRAP
// ==========================================

pub fn bootstrap() -> Result<Config, BootstrapError> {
    bootstrap_from(Path::new(".env"), |key| env::var(key).ok())
}

fn bootstrap_from<F>(env_path: &Path, system_lookup: F) -> Result<Config, BootstrapError>
where
    F: Fn(&str) -> Option<String>,
{
    let file_values = load_environment_file(env_path)?;

    let config =
        Config::from_lookup(|key| system_lookup(key).or_else(|| file_values.get(key).cloned()))?;

    Ok(config)
}

// ==========================================
// LOAD ENVIRONMENT FILE
// ==========================================

fn load_environment_file(path: &Path) -> Result<HashMap<String, String>, BootstrapError> {
    let mut values = HashMap::new();

    let entries = match dotenvy::from_path_iter(path) {
        Ok(entries) => entries,
        Err(dotenvy::Error::Io(error)) if error.kind() == ErrorKind::NotFound => {
            return Ok(values);
        }

        Err(_) => {
            return Err(BootstrapError::EnvironmentFile);
        }
    };

    for entry in entries {
        let (key, value) = entry.map_err(|_| BootstrapError::EnvironmentFile)?;

        values.entry(key).or_insert(value);
    }

    Ok(values)
}

// ==========================================
// UNIT TESTS
// ==========================================

#[cfg(test)]
mod tests {
    include_project_tests!("tests/unit/foundation/bootstrap.rs");
}
