//! Config file `<root>/.rummarium/config.toml`. Missing file or fields = defaults;
//! unknown fields are errors, so typos don't go unnoticed.

use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tracing_subscriber::EnvFilter;

/// Commented example config, written by `init`, shown by `config show --example`.
pub const EXAMPLE: &str = include_str!("../templates/config.example.toml");

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read config file {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("invalid config file {}", path.display())]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("invalid config file {}: log.level {level:?}", path.display())]
    LogLevel {
        path: PathBuf,
        level: String,
        #[source]
        source: tracing_subscriber::filter::ParseError,
    },
}

#[derive(Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub log: LogConfig,
}

#[derive(Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct LogConfig {
    /// Log filter in RUST_LOG syntax, e.g. `info` or `info,rummarium=debug`.
    pub level: String,
}

impl Default for LogConfig {
    // level `info`
    fn default() -> Self {
        Self {
            level: "info".into(),
        }
    }
}

impl Config {
    /// Load and validate `path`; missing file = defaults.
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::parse(&text, path),
            Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(ConfigError::Read {
                path: path.to_path_buf(),
                source,
            }),
        }
    }

    /// Parse and validate TOML `text`; `path` only used in errors.
    pub fn parse(text: &str, path: &Path) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text).map_err(|source| ConfigError::Parse {
            path: path.to_path_buf(),
            source,
        })?;
        EnvFilter::try_new(&config.log.level).map_err(|source| ConfigError::LogLevel {
            path: path.to_path_buf(),
            level: config.log.level.clone(),
            source,
        })?;
        Ok(config)
    }

    /// Render as TOML, defaults included.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("config is always serializable")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // parse with a dummy path
    fn parse(text: &str) -> Result<Config, ConfigError> {
        Config::parse(text, Path::new("config.toml"))
    }

    #[test]
    fn empty_file_gives_defaults() {
        assert_eq!(parse("").unwrap(), Config::default());
    }

    #[test]
    fn reads_log_level() {
        let config = parse("[log]\nlevel = \"debug\"").unwrap();
        assert_eq!(config.log.level, "debug");
    }

    #[test]
    fn rejects_unknown_fields() {
        assert!(parse("[log]\nlevle = \"debug\"").is_err());
        assert!(parse("[unknown]").is_err());
    }

    #[test]
    fn rejects_invalid_log_level() {
        assert!(matches!(
            parse("[log]\nlevel = \"=,=\""),
            Err(ConfigError::LogLevel { .. })
        ));
    }

    #[test]
    fn missing_file_gives_defaults() {
        let dir = tempfile::tempdir().unwrap();
        let config = Config::load(&dir.path().join("config.toml")).unwrap();
        assert_eq!(config, Config::default());
    }

    #[test]
    fn shown_config_parses_back() {
        let config = Config::default();
        assert_eq!(parse(&config.to_toml()).unwrap(), config);
    }

    // keep example in sync: every listed option, uncommented, must give the defaults
    #[test]
    fn example_lists_defaults() {
        assert_eq!(parse(EXAMPLE).unwrap(), Config::default());
        // options are `#key = value`, explanations `# text`
        let uncommented: String = EXAMPLE
            .lines()
            .map(|line| match line.strip_prefix('#') {
                Some(option) if option.starts_with(|c: char| c.is_ascii_alphabetic()) => option,
                _ => line,
            })
            .map(|line| format!("{line}\n"))
            .collect();
        assert_ne!(uncommented, EXAMPLE, "example has no options");
        assert_eq!(parse(&uncommented).unwrap(), Config::default());
    }
}
