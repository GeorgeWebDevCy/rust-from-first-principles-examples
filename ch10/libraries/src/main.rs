use anyhow::{Context, Result, bail};
use thiserror::Error;

#[derive(Debug, Error)]
enum ConfigError {
    #[error("line {line}: expected key=value")]
    MissingEquals { line: usize },
    #[error("line {line}: unknown key {key:?}")]
    UnknownKey { line: usize, key: String },
    #[error("line {line}: not a number")]
    BadNumber {
        line: usize,
        source: std::num::ParseIntError,
    },
}

#[derive(Debug, Default)]
struct Config {
    retries: u32,
    timeout: u32,
}

fn parse_config(text: &str) -> Result<Config, ConfigError> {
    let mut config = Config::default();
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(ConfigError::MissingEquals { line: number });
        };
        let value: u32 = value
            .trim()
            .parse()
            .map_err(|source| ConfigError::BadNumber {
                line: number,
                source,
            })?;
        match key.trim() {
            "retries" => config.retries = value,
            "timeout" => config.timeout = value,
            other => {
                return Err(ConfigError::UnknownKey {
                    line: number,
                    key: other.to_string(),
                });
            }
        }
    }
    Ok(config)
}

fn load(name: &str, text: &str) -> Result<Config> {
    let config = parse_config(text).with_context(|| format!("cannot load {name}"))?;
    if config.retries == 0 {
        bail!("{name}: retries must be at least 1");
    }
    Ok(config)
}

fn main() {
    let files = [
        ("a.conf", "retries = 3\ntimeout = 20"),
        ("b.conf", "retries = 3\ntimeout = soon"),
        ("c.conf", "retries = 0"),
    ];
    for (name, text) in files {
        match load(name, text) {
            Ok(config) => println!("{name}: {config:?}"),
            Err(error) => println!("{name}: {error:#}"),
        }
    }

    let error = load("b.conf", files[1].1).unwrap_err();
    println!("---\n{error:?}");
}
