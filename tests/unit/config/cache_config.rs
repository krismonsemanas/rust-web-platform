
use super::{CacheConfig, CacheDriver};
use crate::config::{reader::ConfigReader, ConfigError};
use crate::app::support::ProjectPaths;

use std::{
    collections::HashMap,
    time::Duration,
};

fn make_paths() -> ProjectPaths {
    ProjectPaths::new(
        std::env::temp_dir().join("rust-web-platform-cache-tests")
    )
    .unwrap()
}

fn make_config_with_paths(
    values: &[(&str, &str)],
    paths: &ProjectPaths,
) -> Result<CacheConfig, ConfigError> {
    let map: HashMap<String, String> = values
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();

    let reader = ConfigReader::new(|key| map.get(key).cloned());

    CacheConfig::from_reader(&reader, paths)
}

// ==========================================
// DEFAULT CONFIGURATION
// ==========================================

#[test]
fn test_default_cache_configuration() {
    let paths = make_paths();
    let config = make_config_with_paths(&[], &paths).unwrap();

    assert_eq!(config.driver, CacheDriver::File);
    assert_eq!(config.path, paths.cache_path());
    assert_eq!(config.prefix, "rust_web_platform");
    assert_eq!(config.default_ttl, Duration::from_secs(3600));
}

// ==========================================
// CACHE DRIVER
// ==========================================

#[test]
fn test_file_driver() {
    let config = make_config_with_paths(
        &[("CACHE_DRIVER", "file")],
        &make_paths(),
    )
    .unwrap();

    assert_eq!(config.driver, CacheDriver::File);
}

#[test]
fn test_memory_driver() {
    let config = make_config_with_paths(
        &[("CACHE_DRIVER", "memory")],
        &make_paths(),
    )
    .unwrap();

    assert_eq!(config.driver, CacheDriver::Memory);
}

#[test]
fn test_driver_parsing_is_case_insensitive() {
    assert_eq!(
        CacheDriver::try_from(" MEMORY ").unwrap(),
        CacheDriver::Memory
    );
}

#[test]
fn test_invalid_cache_driver() {
    assert!(CacheDriver::try_from("redis").is_err());
}

// ==========================================
// CACHE PATH
// ==========================================

#[test]
fn test_custom_relative_cache_path() {
    let paths = make_paths();

    let config = make_config_with_paths(
        &[("CACHE_PATH", "custom/cache")],
        &paths,
    )
    .unwrap();

    assert_eq!(config.path, paths.resolve("custom/cache"));
}

#[test]
fn test_empty_cache_path_uses_default() {
    let paths = make_paths();

    let config = make_config_with_paths(
        &[("CACHE_PATH", "   ")],
        &paths,
    )
    .unwrap();

    assert_eq!(config.path, paths.cache_path());
}

#[test]
fn test_absolute_cache_path_is_preserved() {
    let paths = make_paths();
    let absolute_path = std::env::temp_dir().join("custom-cache");

    let path_value = absolute_path.to_string_lossy().into_owned();

    let config = make_config_with_paths(
        &[("CACHE_PATH", &path_value)],
        &paths,
    )
    .unwrap();

   assert_eq!(config.path, absolute_path);
}

// ==========================================
// CACHE PREFIX
// ==========================================

#[test]
fn test_custom_cache_prefix() {
    let config = make_config_with_paths(
        &[("CACHE_PREFIX", "my_application")],
        &make_paths(),
    )
    .unwrap();

    assert_eq!(config.prefix, "my_application");
}

#[test]
fn test_empty_cache_prefix_is_rejected() {
    let result = make_config_with_paths(
        &[("CACHE_PREFIX", "   ")],
        &make_paths(),
    );

    assert!(result.is_err());
}

// ==========================================
// CACHE TTL
// ==========================================

#[test]
fn test_custom_cache_ttl() {
    let config = make_config_with_paths(
        &[("CACHE_TTL", "120")],
        &make_paths(),
    )
    .unwrap();

    assert_eq!(config.default_ttl, Duration::from_secs(120));
}

#[test]
fn test_zero_cache_ttl_is_rejected() {
    let result = make_config_with_paths(
        &[("CACHE_TTL", "0")],
        &make_paths(),
    );

    assert!(result.is_err());
}

#[test]
fn test_invalid_cache_ttl_is_rejected() {
    let result = make_config_with_paths(
        &[("CACHE_TTL", "invalid")],
        &make_paths(),
    );

    assert!(result.is_err());
}
