
use super::{BootstrapError, bootstrap_from};

use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

const VALID_ENV: &str = "\
APP_NAME=\"Bootstrap Test\"\n\
DB_CONNECTION=sqlite\n\
DB_DATABASE=:memory:\n\
DB_MAX_CONNECTIONS=1\n";

struct TempEnvFile {
    path: PathBuf,
}

impl TempEnvFile {
    fn new(contents: &str) -> Self {
        let path = unique_path();

        fs::write(&path, contents).unwrap();

        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempEnvFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

fn unique_path() -> PathBuf {
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

    std::env::temp_dir().join(format!(
        "rust-web-platform-bootstrap-{}-{id}.env",
        std::process::id()
    ))
}

// ==========================================
// MISSING ENVIRONMENT FILE
// ==========================================

#[test]
fn test_missing_environment_file_is_ignored() {
    let path = unique_path();

    let config = bootstrap_from(&path, |key| match key {
        "APP_NAME" => Some("System Application".to_owned()),
        "DB_CONNECTION" => Some("sqlite".to_owned()),
        "DB_DATABASE" => Some(":memory:".to_owned()),
        "DB_MAX_CONNECTIONS" => Some("1".to_owned()),
        _ => None,
    })
    .unwrap();

    assert_eq!(config.app.name, "System Application");
}

// ==========================================
// VALID ENVIRONMENT FILE
// ==========================================

#[test]
fn test_valid_environment_file_loads_configuration() {
    let file = TempEnvFile::new(VALID_ENV);

    let config = bootstrap_from(file.path(), |_| None).unwrap();

    assert_eq!(config.app.name, "Bootstrap Test");
}

// ==========================================
// ENVIRONMENT PRECEDENCE
// ==========================================

#[test]
fn test_system_environment_overrides_file_values() {
    let file = TempEnvFile::new(VALID_ENV);

    let config = bootstrap_from(file.path(), |key| match key {
        "APP_NAME" => Some("System Application".to_owned()),
        _ => None,
    })
    .unwrap();

    assert_eq!(config.app.name, "System Application");
}

// ==========================================
// INVALID ENVIRONMENT FILE
// ==========================================

#[test]
fn test_invalid_environment_file_is_rejected() {
    let file = TempEnvFile::new("=invalid\n");

    let result = bootstrap_from(file.path(), |_| None);

    assert!(matches!(
        result,
        Err(BootstrapError::EnvironmentFile)
    ));
}

// ==========================================
// DUPLICATE ENVIRONMENT KEYS
// ==========================================

#[test]
fn test_duplicate_environment_keys_keep_first_value() {
    let contents = "\
APP_NAME=\"First Application\"\n\
APP_NAME=\"Second Application\"\n\
DB_CONNECTION=sqlite\n\
DB_DATABASE=:memory:\n\
DB_MAX_CONNECTIONS=1\n";

    let file = TempEnvFile::new(contents);

    let config = bootstrap_from(file.path(), |_| None).unwrap();

    assert_eq!(config.app.name, "First Application");
}

// ==========================================
// CONFIGURATION VALIDATION
// ==========================================

#[test]
fn test_configuration_errors_are_preserved() {
    let contents = "\
APP_PORT=invalid\n\
DB_CONNECTION=sqlite\n\
DB_DATABASE=:memory:\n\
DB_MAX_CONNECTIONS=1\n";

    let file = TempEnvFile::new(contents);

    let result = bootstrap_from(file.path(), |_| None);

    assert!(matches!(
        result,
        Err(BootstrapError::Configuration(_))
    ));
}

// ==========================================
// PROCESS ENVIRONMENT ISOLATION
// ==========================================

#[test]
fn test_environment_file_does_not_mutate_process_environment() {
    let marker = format!(
        "BOOTSTRAP_TEST_MARKER_{}_{}",
        std::process::id(),
        NEXT_ID.fetch_add(1, Ordering::Relaxed)
    );

    assert!(std::env::var(&marker).is_err());

    let contents = format!(
        "{VALID_ENV}{marker}=from_file\n"
    );

    let file = TempEnvFile::new(&contents);

    bootstrap_from(file.path(), |_| None).unwrap();

    assert!(std::env::var(&marker).is_err());
}
