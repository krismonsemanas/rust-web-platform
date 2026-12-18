
use super::{CookieSameSite, SessionConfig, SessionDriver};
use crate::{
    config::{app::AppEnvironment, reader::ConfigReader, ConfigError},
    app::support::ProjectPaths,
};

use std::{
    collections::HashMap,
    time::Duration,
};

fn make_paths() -> ProjectPaths {
    ProjectPaths::new(
        std::env::temp_dir().join("rust-web-platform-session-tests"),
    )
    .unwrap()
}

fn make_config(
    values: &[(&str, &str)],
    paths: &ProjectPaths,
    environment: AppEnvironment,
) -> Result<SessionConfig, ConfigError> {
    let map: HashMap<String, String> = values
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();

    let reader = ConfigReader::new(|key| map.get(key).cloned());

    SessionConfig::from_reader(&reader, paths, environment)
}

// ==========================================
// DEFAULT CONFIGURATION
// ==========================================

#[test]
fn test_default_session_configuration() {
    let paths = make_paths();

    let config = make_config(
        &[],
        &paths,
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.driver, SessionDriver::File);
    assert_eq!(config.lifetime, Duration::from_secs(7200));
    assert_eq!(config.path, paths.sessions_path());

    assert_eq!(
        config.cookie.name,
        "rust_web_platform_session"
    );

    assert_eq!(config.cookie.path, "/");
    assert_eq!(config.cookie.domain, None);
    assert!(!config.cookie.secure);
    assert!(config.cookie.http_only);
    assert_eq!(config.cookie.same_site, CookieSameSite::Lax);
}

// ==========================================
// SESSION DRIVER
// ==========================================

#[test]
fn test_file_session_driver() {
    let config = make_config(
        &[("SESSION_DRIVER", "file")],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.driver, SessionDriver::File);
}

#[test]
fn test_memory_session_driver() {
    let config = make_config(
        &[("SESSION_DRIVER", "memory")],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.driver, SessionDriver::Memory);
}

#[test]
fn test_session_driver_parsing_is_case_insensitive() {
    assert_eq!(
        SessionDriver::try_from(" MEMORY ").unwrap(),
        SessionDriver::Memory
    );
}

#[test]
fn test_invalid_session_driver() {
    assert!(SessionDriver::try_from("redis").is_err());
}

// ==========================================
// SESSION LIFETIME
// ==========================================

#[test]
fn test_custom_session_lifetime() {
    let config = make_config(
        &[("SESSION_LIFETIME", "3600")],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.lifetime, Duration::from_secs(3600));
}

#[test]
fn test_zero_session_lifetime_is_rejected() {
    assert!(
        make_config(
            &[("SESSION_LIFETIME", "0")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

#[test]
fn test_invalid_session_lifetime_is_rejected() {
    assert!(
        make_config(
            &[("SESSION_LIFETIME", "invalid")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

// ==========================================
// SESSION PATH
// ==========================================

#[test]
fn test_custom_relative_session_path() {
    let paths = make_paths();

    let config = make_config(
        &[("SESSION_PATH", "custom/sessions")],
        &paths,
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(
        config.path,
        paths.resolve("custom/sessions")
    );
}

#[test]
fn test_absolute_session_path_is_preserved() {
    let paths = make_paths();

    let absolute_path = std::env::temp_dir().join("custom-sessions");

    let path_value = absolute_path.to_string_lossy().into_owned();

    let config = make_config(
        &[("SESSION_PATH", &path_value)],
        &paths,
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.path, absolute_path);
}

#[test]
fn test_empty_session_path_uses_default() {
    let paths = make_paths();

    let config = make_config(
        &[("SESSION_PATH", "   ")],
        &paths,
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.path, paths.sessions_path());
}

// ==========================================
// COOKIE CONFIGURATION
// ==========================================

#[test]
fn test_custom_cookie_configuration() {
    let config = make_config(
        &[
            ("SESSION_COOKIE_NAME", "custom_session"),
            ("SESSION_COOKIE_PATH", "/admin"),
            ("SESSION_COOKIE_DOMAIN", ".example.com"),
            ("SESSION_COOKIE_SECURE", "true"),
            ("SESSION_COOKIE_HTTP_ONLY", "false"),
            ("SESSION_COOKIE_SAME_SITE", "strict"),
        ],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.cookie.name, "custom_session");
    assert_eq!(config.cookie.path, "/admin");
    assert_eq!(
        config.cookie.domain.as_deref(),
        Some(".example.com")
    );
    assert!(config.cookie.secure);
    assert!(!config.cookie.http_only);
    assert_eq!(config.cookie.same_site, CookieSameSite::Strict);
}

// ==========================================
// COOKIE NAME VALIDATION
// ==========================================

#[test]
fn test_invalid_cookie_name_is_rejected() {
    assert!(
        make_config(
            &[("SESSION_COOKIE_NAME", "invalid cookie")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

// ==========================================
// COOKIE PATH VALIDATION
// ==========================================

#[test]
fn test_invalid_cookie_path_is_rejected() {
    assert!(
        make_config(
            &[("SESSION_COOKIE_PATH", "relative/path")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

// ==========================================
// COOKIE DOMAIN VALIDATION
// ==========================================

#[test]
fn test_invalid_cookie_domain_is_rejected() {
    assert!(
        make_config(
            &[("SESSION_COOKIE_DOMAIN", "-invalid.example.com")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

// ==========================================
// SECURE COOKIE DEFAULTS
// ==========================================

#[test]
fn test_production_defaults_secure_cookie_to_true() {
    let config = make_config(
        &[],
        &make_paths(),
        AppEnvironment::Production,
    )
    .unwrap();

    assert!(config.cookie.secure);
}

#[test]
fn test_staging_defaults_secure_cookie_to_true() {
    let config = make_config(
        &[],
        &make_paths(),
        AppEnvironment::Staging,
    )
    .unwrap();

    assert!(config.cookie.secure);
}

#[test]
fn test_development_defaults_secure_cookie_to_false() {
    let config = make_config(
        &[],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert!(!config.cookie.secure);
}

// ==========================================
// SAME SITE VALIDATION
// ==========================================

#[test]
fn test_cookie_same_site_values() {
    assert_eq!(
        CookieSameSite::try_from("strict").unwrap(),
        CookieSameSite::Strict
    );

    assert_eq!(
        CookieSameSite::try_from("lax").unwrap(),
        CookieSameSite::Lax
    );

    assert_eq!(
        CookieSameSite::try_from("none").unwrap(),
        CookieSameSite::None
    );
}

#[test]
fn test_invalid_cookie_same_site_is_rejected() {
    assert!(CookieSameSite::try_from("invalid").is_err());
}

#[test]
fn test_same_site_none_requires_secure_cookie() {
    assert!(
        make_config(
            &[("SESSION_COOKIE_SAME_SITE", "none")],
            &make_paths(),
            AppEnvironment::Development,
        )
        .is_err()
    );
}

#[test]
fn test_same_site_none_accepts_secure_cookie() {
    let config = make_config(
        &[
            ("SESSION_COOKIE_SAME_SITE", "none"),
            ("SESSION_COOKIE_SECURE", "true"),
        ],
        &make_paths(),
        AppEnvironment::Development,
    )
    .unwrap();

    assert_eq!(config.cookie.same_site, CookieSameSite::None);
    assert!(config.cookie.secure);
}
