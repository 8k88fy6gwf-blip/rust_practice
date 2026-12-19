//! Error handling: Result/Option, `?`, From conversions, custom errors.

use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
pub enum ConfigError {
    Empty,
    InvalidPort(String),
    InvalidNumber(ParseIntError),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Empty => write!(f, "configuration is empty"),
            ConfigError::InvalidPort(s) => write!(f, "invalid port: {s}"),
            ConfigError::InvalidNumber(e) => write!(f, "invalid number: {e}"),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::InvalidNumber(e) => Some(e),
            _ => None,
        }
    }
}

impl From<ParseIntError> for ConfigError {
    fn from(e: ParseIntError) -> Self {
        ConfigError::InvalidNumber(e)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Config {
    pub port: u16,
    pub workers: usize,
}

/// Parse `key=value` lines. Demonstrates `?`, explicit errors, and `From`.
pub fn parse_config(text: &str) -> Result<Config, ConfigError> {
    if text.trim().is_empty() {
        return Err(ConfigError::Empty);
    }
    let mut port: Option<u16> = None;
    let mut workers: usize = 1;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (k, v) = line
            .split_once('=')
            .ok_or_else(|| ConfigError::InvalidPort(line.to_string()))?;
        match k.trim() {
            "port" => {
                let n: u16 = v
                    .trim()
                    .parse()
                    .map_err(|_| ConfigError::InvalidPort(v.trim().to_string()))?;
                port = Some(n);
            }
            "workers" => {
                // `?` uses From<ParseIntError> for ConfigError.
                workers = v.trim().parse()?;
            }
            other => {
                return Err(ConfigError::InvalidPort(format!("unknown key {other}")));
            }
        }
    }
    let port = port.ok_or_else(|| ConfigError::InvalidPort("missing port".into()))?;
    Ok(Config { port, workers })
}

/// Option + `?` example: lookup and parse one level deep.
pub fn lookup_port(map: &[(String, String)], key: &str) -> Option<u16> {
    let value = map.iter().find(|(k, _)| k == key).map(|(_, v)| v)?;
    value.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_config() {
        let cfg = parse_config("port=8080\nworkers=4\n").unwrap();
        assert_eq!(
            cfg,
            Config {
                port: 8080,
                workers: 4
            }
        );
    }

    #[test]
    fn error_paths_and_conversion() {
        assert!(matches!(parse_config("  "), Err(ConfigError::Empty)));
        assert!(matches!(
            parse_config("port=notnum"),
            Err(ConfigError::InvalidPort(_))
        ));
        // workers parse failure converts ParseIntError through From + `?`.
        assert!(matches!(
            parse_config("port=80\nworkers=x"),
            Err(ConfigError::InvalidNumber(_))
        ));
    }

    #[test]
    fn display_and_source() {
        let e = parse_config("port=80\nworkers=x").unwrap_err();
        assert!(e.to_string().contains("invalid number"));
        assert!(std::error::Error::source(&e).is_some());
    }

    #[test]
    fn option_question_mark() {
        let entries = vec![
            ("port".to_string(), "443".to_string()),
            ("bad".to_string(), "no".to_string()),
        ];
        assert_eq!(lookup_port(&entries, "port"), Some(443));
        assert_eq!(lookup_port(&entries, "bad"), None);
        assert_eq!(lookup_port(&entries, "missing"), None);
    }
}
