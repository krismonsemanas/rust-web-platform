use super::*;

fn make_config(filter: &str) -> LoggingConfig {
    LoggingConfig {
        filter: filter.to_owned(),
    }
}

// ==========================================
// VALID FILTER
// ==========================================

#[test]
fn test_valid_global_filter() {
    let config = make_config("info");

    assert!(build_filter(&config).is_ok());
}

#[test]
fn test_valid_target_filter() {
    let config = make_config(
        "info,rust_web_platform=debug,tower_http=debug",
    );

    assert!(build_filter(&config).is_ok());
}

// ==========================================
// INVALID FILTER
// ==========================================

#[test]
fn test_invalid_filter_is_rejected() {
    let config = make_config(
        "rust_web_platform=invalid_level",
    );

    assert!(matches!(
        build_filter(&config),
        Err(LoggingError::InvalidFilter(_))
    ));
}

#[test]
fn test_invalid_filter_prevents_initialization() {
    let config = make_config(
        "info,tower_http=invalid_level",
    );

    assert!(matches!(
        initialize_logging(&config),
        Err(LoggingError::InvalidFilter(_))
    ));
}