use super::*;
use std::collections::HashMap;

// ==========================================
// TEST CONFIGURATION FACTORY
// ==========================================

fn make_config(values: &[(&str, &str)]) -> Result<AppConfig, ConfigError> {
    let map: HashMap<String, String> = values
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();

    AppConfig::from_lookup(|key| map.get(key).cloned())
}

// ==========================================
// DEFAULT CONFIGURATION
// ==========================================

#[test]
fn test_default_configuration() {
    let config = make_config(&[]).unwrap();

    assert_eq!(config.name, "RustWebPlatform");
    assert_eq!(config.host, "127.0.0.1");
    assert_eq!(config.port, 8000);
    assert_eq!(config.environment, AppEnvironment::Development);
    assert!(config.debug);
    assert_eq!(config.timezone, "Asia/Jakarta");
    assert_eq!(config.locale, "id-ID");
    assert!(config.app_key.is_none());
}

// ==========================================
// ENVIRONMENT
// ==========================================

#[test]
fn test_valid_environments() {
    let environments = [
        ("development", AppEnvironment::Development),
        ("testing", AppEnvironment::Testing),
        ("staging", AppEnvironment::Staging),
        ("production", AppEnvironment::Production),
    ];

    for (input, expected) in environments {
        let result = AppEnvironment::try_from(input).unwrap();

        assert_eq!(result, expected);
    }
}

#[test]
fn test_invalid_environment() {
    let result = make_config(&[("APP_ENV", "unknown")]);

    assert!(result.is_err());
}

#[test]
fn test_production_defaults_debug_to_false() {
    let config = make_config(&[("APP_ENV", "production")]).unwrap();

    assert!(!config.debug);
}

// ==========================================
// PORT
// ==========================================

#[test]
fn test_valid_port() {
    let reader = ConfigReader::new(|_: &str| Some("8000".to_owned()));

    let result = reader.parse::<u16>("APP_PORT", 8000);

    assert_eq!(result.unwrap(), 8000);
}

#[test]
fn test_invalid_port() {
    for value in ["invalid", "65536"] {
        let reader = ConfigReader::new(|_: &str| Some(value.to_owned()));

        let result = reader.parse::<u16>("APP_PORT", 8000);

        assert!(result.is_err());
    }
}

// ==========================================
// BOOLEAN
// ==========================================

#[test]
fn test_boolean_true_values() {
    for value in ["true", "1", "yes", "on"] {
        let reader = ConfigReader::new(|_: &str| Some(value.to_owned()));

        let result = reader.boolean("APP_DEBUG", false);

        assert!(result.unwrap());
    }
}

#[test]
fn test_boolean_false_values() {
    for value in ["false", "0", "no", "off"] {
        let reader = ConfigReader::new(|_: &str| Some(value.to_owned()));

        let result = reader.boolean("APP_DEBUG", true);

        assert!(!result.unwrap());
    }
}

#[test]
fn test_invalid_boolean() {
    let reader = ConfigReader::new(|_: &str| Some("maybe".to_owned()));

    let result = reader.boolean("APP_DEBUG", false);

    assert!(result.is_err());
}

// ==========================================
// SECRET SECURITY
// ==========================================

#[test]
fn test_secret_redaction() {
    let secret = SecretString::new("super-secret-value");

    let output = format!("{:?}", secret);

    assert!(!output.contains("super-secret-value"));
    assert!(output.contains("REDACTED"));
}

#[test]
fn test_app_config_debug_redacts_secret() {
    let config = make_config(&[("APP_KEY", "super-secret-value")]).unwrap();

    let output = format!("{:?}", config);

    assert!(!output.contains("super-secret-value"));
    assert!(output.contains("REDACTED"));
}

// ==========================================
// CONFIGURATION VALIDATION
// ==========================================

#[test]
fn test_app_config_rejects_invalid_port() {
    let result = make_config(&[("APP_PORT", "invalid")]);

    assert!(result.is_err());
}

#[test]
fn test_app_config_rejects_invalid_debug_value() {
    let result = make_config(&[("APP_DEBUG", "maybe")]);

    assert!(result.is_err());
}

#[test]
fn test_app_config_ignores_placeholder_secret() {
    let config = make_config(&[("APP_KEY", "base64:REPLACE_WITH_GENERATED_SECRET")]).unwrap();

    assert!(config.app_key.is_none());
}
