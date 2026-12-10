use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

#[derive(Debug)]
enum ConfigError {
    MissingEquals { line: usize },
    UnknownKey { line: usize, key: String },
    BadNumber { line: usize, source: ParseIntError },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::MissingEquals { line } => write!(f, "line {line}: expected key=value"),
            ConfigError::UnknownKey { line, key } => write!(f, "line {line}: unknown key {key:?}"),
            ConfigError::BadNumber { line, .. } => write!(f, "line {line}: not a number"),
        }
    }
}

impl Error for ConfigError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ConfigError::BadNumber { source, .. } => Some(source),
            _ => None,
        }
    }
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

#[derive(Debug)]
enum AppError {
    Config(ConfigError),
    TooManyRetries(u32),
}

impl From<ConfigError> for AppError {
    fn from(error: ConfigError) -> Self {
        AppError::Config(error)
    }
}

fn total_wait(text: &str) -> Result<u32, AppError> {
    let config = parse_config(text)?;
    if config.retries > 5 {
        return Err(AppError::TooManyRetries(config.retries));
    }
    Ok(config.retries * config.timeout)
}

fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut current = error.source();
    while let Some(cause) = current {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        current = cause.source();
    }
    text
}

fn main() {
    let inputs = [
        "# defaults\nretries = 3\ntimeout = 20",
        "retries 3",
        "retries = 3\ncolour = 7",
        "retries = 3\ntimeout = soon",
    ];
    for text in inputs {
        match parse_config(text) {
            Ok(config) => println!("ok: {config:?}"),
            Err(error) => println!("error: {}", report(&error)),
        }
    }

    for text in ["retries = 2\ntimeout = 30", "retries = 9", "retries = x"] {
        match total_wait(text) {
            Ok(seconds) => println!("wait up to {seconds}s"),
            Err(AppError::TooManyRetries(count)) => println!("{count} retries is too many"),
            Err(AppError::Config(error)) => println!("bad config: {}", report(&error)),
        }
    }
}
