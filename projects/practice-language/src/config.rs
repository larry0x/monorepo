use std::fs;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use thiserror::Error;

/// Errors raised while loading or validating TOML server configuration.
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("explicit configuration file does not exist: {0}")]
    MissingExplicitConfig(PathBuf),
    #[error("failed to read configuration file {path}: {source}")]
    ReadFailed {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("failed to parse TOML configuration: {0}")]
    ParseFailed(#[from] toml::de::Error),
    #[error("invalid configuration value for `{field}`: {reason}")]
    InvalidValue { field: &'static str, reason: String },
}

/// Runtime HTTP server configuration loaded from `config.toml` and overridden
/// by explicit CLI flags.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    pub bind: SocketAddr,
    pub base_url: Option<String>,
    pub log_level: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            bind: SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), 8080),
            base_url: None,
            log_level: "info".to_owned(),
        }
    }
}

/// Pure-function TOML configuration parser and validator.
pub fn parse_config_toml(raw: &str) -> Result<AppConfig, ConfigError> {
    let config: AppConfig = toml::from_str(raw)?;
    validate_config(&config)?;
    Ok(config)
}

/// Pure-function validator enforcing configuration invariants.
pub fn validate_config(config: &AppConfig) -> Result<(), ConfigError> {
    if config.log_level.trim().is_empty() {
        return Err(ConfigError::InvalidValue {
            field: "log_level",
            reason: "must not be empty".into(),
        });
    }
    if let Some(url) = &config.base_url {
        if url.trim() != url || url.is_empty() {
            return Err(ConfigError::InvalidValue {
                field: "base_url",
                reason: "must be non-empty without surrounding whitespace".into(),
            });
        }
        if !url.starts_with("http://") && !url.starts_with("https://") {
            return Err(ConfigError::InvalidValue {
                field: "base_url",
                reason: "must start with http:// or https://".into(),
            });
        }
    }
    Ok(())
}

/// Pure-function application of CLI flag overrides onto parsed configuration.
pub fn apply_cli_overrides(mut config: AppConfig, bind_override: Option<SocketAddr>) -> AppConfig {
    if let Some(bind) = bind_override {
        config.bind = bind;
    }
    config
}

/// Loads configuration from `path`. When `explicit_override` is `false`
/// (the default XDG config path) and the file does not exist, returns
/// [`AppConfig::default`]. When `explicit_override` is `true` (`--config` was
/// passed), a missing file returns [`ConfigError::MissingExplicitConfig`].
pub fn load_config_file(path: &Path, explicit_override: bool) -> Result<AppConfig, ConfigError> {
    if !path.exists() {
        if explicit_override {
            return Err(ConfigError::MissingExplicitConfig(path.to_path_buf()));
        }
        return Ok(AppConfig::default());
    }
    let raw = fs::read_to_string(path).map_err(|source| ConfigError::ReadFailed {
        path: path.to_path_buf(),
        source,
    })?;
    parse_config_toml(&raw)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_toml_and_defaults_omitted_fields() {
        let cfg = parse_config_toml(
            r#"
            bind = "0.0.0.0:3000"
            base_url = "https://practice.example.org"
            "#,
        )
        .unwrap();
        assert_eq!(cfg.bind, "0.0.0.0:3000".parse::<SocketAddr>().unwrap());
        assert_eq!(
            cfg.base_url.as_deref(),
            Some("https://practice.example.org")
        );
        assert_eq!(cfg.log_level, "info");
    }

    #[test]
    fn rejects_unknown_fields_and_invalid_values() {
        assert!(matches!(
            parse_config_toml("unknown_key = true"),
            Err(ConfigError::ParseFailed(_))
        ));
        assert!(matches!(
            parse_config_toml(r#"base_url = "ftp://example.org""#),
            Err(ConfigError::InvalidValue {
                field: "base_url",
                ..
            })
        ));
        assert!(matches!(
            parse_config_toml(r#"log_level = "   ""#),
            Err(ConfigError::InvalidValue {
                field: "log_level",
                ..
            })
        ));
    }

    #[test]
    fn cli_bind_override_replaces_config_bind() {
        let base = AppConfig::default();
        let custom: SocketAddr = "127.0.0.1:9090".parse().unwrap();
        let merged = apply_cli_overrides(base, Some(custom));
        assert_eq!(merged.bind, custom);
    }

    #[test]
    fn missing_default_config_uses_defaults_while_missing_explicit_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("config.toml");

        assert_eq!(
            load_config_file(&missing, false).unwrap(),
            AppConfig::default()
        );
        assert!(matches!(
            load_config_file(&missing, true),
            Err(ConfigError::MissingExplicitConfig(_))
        ));
    }
}
