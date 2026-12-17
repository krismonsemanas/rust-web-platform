use super::*;
use std::collections::HashMap;

fn make_config(
    values: &[(&str, &str)],
    debug: bool,
) -> Result<LoggingConfig, ConfigError> {
    let map: HashMap<String, String> = values
        .iter()
        .map(|(key, value)| {
            (key.to_string(), value.to_string())
        })
        .collect();

    let reader = ConfigReader::new(
        |key| map.get(key).cloned()
    );

    LoggingConfig::from_reader(&reader, debug)
}

// ==========================================
// DEFAULT CONFIGURATION
// ==========================================

#[test]
fn test_debug_default_log_filter() {
    let config = make_config(&[], true).unwrap();

    assert_eq!(
        config.filter,
        "info,rust_web_platform=debug,tower_http=debug"
    );
}

#[test]
fn test_non_debug_default_log_filter() {
    let config = make_config(&[], false).unwrap();

    assert_eq!(config.filter, "info");
}

// ==========================================
// CUSTOM CONFIGURATION
// ==========================================

#[test]
fn test_custom_log_filter() {
    let config = make_config(
        &[("RUST_LOG", "warn")],
        true,
    )
    .unwrap();

    assert_eq!(config.filter, "warn");
}

#[test]
fn test_log_filter_trims_whitespace() {
    let config = make_config(
        &[("RUST_LOG", " debug ")],
        false,
    )
    .unwrap();

    assert_eq!(config.filter, "debug");
}

// ==========================================
// VALIDATION
// ==========================================

#[test]
fn test_empty_log_filter_is_rejected() {
    let result = make_config(
        &[("RUST_LOG", "")],
        false,
    );

    assert!(result.is_err());
}

#[test]
fn test_whitespace_log_filter_is_rejected() {
    let result = make_config(
        &[("RUST_LOG", "   ")],
        false,
    );

    assert!(result.is_err());
}