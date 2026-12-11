//! Layered configuration: built-in defaults, then a TOML file, then environment
//! variables, then command-line flags. Each layer overrides the ones before it,
//! and every setting remembers which layer it came from.
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// A value that must never be printed or logged, such as an API key. It has no
/// `Display`, and its `Debug` hides the value, so it can sit in a struct that
/// derives `Debug` without leaking.
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Secret {
        Secret(value.into())
    }

    /// The value itself, for the one place that needs it: the request header.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("Secret(hidden)")
    }
}

/// Where a setting's value came from.
#[derive(Debug, Clone, PartialEq)]
pub enum Origin {
    Default,
    File(PathBuf),
    Env(&'static str),
    Flag(&'static str),
}

impl fmt::Display for Origin {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Origin::Default => f.write_str("default"),
            Origin::File(path) => write!(f, "{}", path.display()),
            Origin::Env(name) => write!(f, "environment variable {name}"),
            Origin::Flag(name) => write!(f, "flag {name}"),
        }
    }
}

/// A value and where it came from.
#[derive(Debug, Clone, PartialEq)]
pub struct Setting<T> {
    pub value: T,
    pub origin: Origin,
}

impl<T> Setting<T> {
    fn default(value: T) -> Setting<T> {
        Setting {
            value,
            origin: Origin::Default,
        }
    }

    /// Replaces the value if a later layer has one.
    fn set(&mut self, value: Option<T>, origin: Origin) {
        if let Some(value) = value {
            *self = Setting { value, origin };
        }
    }
}

/// What a configuration file may contain. Every field is optional, because a
/// file sets only what it wants to change, and unknown fields are mistakes.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    embedder: Option<String>,
    sources: Option<usize>,
    model: Option<ModelSection>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelSection {
    base_url: Option<String>,
    name: Option<String>,
    /// Accepted only so that it can be refused with a clear message.
    api_key: Option<toml::Value>,
}

/// The settings a program runs with.
#[derive(Debug)]
pub struct Settings {
    pub embedder: Setting<String>,
    pub sources: Setting<usize>,
    pub base_url: Setting<String>,
    pub model: Option<Setting<String>>,
    /// From the environment only: keys never belong in files.
    pub api_key: Option<Secret>,
}

/// Flags given on the command line; `None` means not given.
#[derive(Debug, Default)]
pub struct Flags {
    pub embedder: Option<String>,
    pub sources: Option<usize>,
}

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("{} is not a valid configuration file", path.display())]
    Parse {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("{} contains an API key; remove it and set LLM_API_KEY instead", path.display())]
    KeyInFile { path: PathBuf },
    #[error("{name} must be a whole number, not {value:?}")]
    NotANumber { name: &'static str, value: String },
}

impl Settings {
    /// Builds the settings from the layers. `file` is the configuration file,
    /// if there is one; `env` looks up an environment variable, so tests can
    /// give their own instead of changing the process's.
    pub fn load(
        file: Option<&Path>,
        env: impl Fn(&str) -> Option<String>,
        flags: Flags,
    ) -> Result<Settings, ConfigError> {
        let mut settings = Settings {
            embedder: Setting::default(String::from("hashing")),
            sources: Setting::default(4),
            base_url: Setting::default(String::from("http://localhost:11434/v1")),
            model: None,
            api_key: None,
        };

        if let Some(path) = file {
            let text = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
                path: path.to_path_buf(),
                source,
            })?;
            let parsed: File = toml::from_str(&text).map_err(|source| ConfigError::Parse {
                path: path.to_path_buf(),
                source,
            })?;
            let model = parsed.model.unwrap_or_default();
            if model.api_key.is_some() {
                return Err(ConfigError::KeyInFile {
                    path: path.to_path_buf(),
                });
            }
            let from_file = || Origin::File(path.to_path_buf());
            settings.embedder.set(parsed.embedder, from_file());
            settings.sources.set(parsed.sources, from_file());
            settings.base_url.set(model.base_url, from_file());
            settings.model = model.name.map(|value| Setting {
                value,
                origin: from_file(),
            });
        }

        settings
            .embedder
            .set(env("LUMEN_EMBEDDER"), Origin::Env("LUMEN_EMBEDDER"));
        if let Some(value) = env("LUMEN_SOURCES") {
            let number = value.parse().map_err(|_| ConfigError::NotANumber {
                name: "LUMEN_SOURCES",
                value,
            })?;
            settings
                .sources
                .set(Some(number), Origin::Env("LUMEN_SOURCES"));
        }
        settings
            .base_url
            .set(env("LLM_BASE_URL"), Origin::Env("LLM_BASE_URL"));
        if let Some(value) = env("LLM_MODEL") {
            settings.model = Some(Setting {
                value,
                origin: Origin::Env("LLM_MODEL"),
            });
        }
        settings.api_key = env("LLM_API_KEY").map(Secret::new);

        settings
            .embedder
            .set(flags.embedder, Origin::Flag("--embedder"));
        settings
            .sources
            .set(flags.sources, Origin::Flag("--sources"));
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|&(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |name| map.get(name).cloned()
    }

    fn file(text: &str) -> tempfile::TempPath {
        let file = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(file.path(), text).unwrap();
        file.into_temp_path()
    }

    #[test]
    fn defaults_apply_when_nothing_is_set() {
        let settings = Settings::load(None, env(&[]), Flags::default()).unwrap();
        assert_eq!(settings.embedder, Setting::default(String::from("hashing")));
        assert_eq!(settings.sources.value, 4);
        assert!(settings.model.is_none());
        assert!(settings.api_key.is_none());
    }

    #[test]
    fn later_layers_win() {
        let path = file("embedder = \"minilm\"\nsources = 6\n[model]\nname = \"small\"\n");
        let settings = Settings::load(
            Some(&path),
            env(&[("LUMEN_SOURCES", "8"), ("LLM_MODEL", "large")]),
            Flags {
                sources: Some(2),
                ..Flags::default()
            },
        )
        .unwrap();
        assert_eq!(settings.embedder.value, "minilm");
        assert_eq!(settings.embedder.origin, Origin::File(path.to_path_buf()));
        assert_eq!(settings.sources.value, 2);
        assert_eq!(settings.sources.origin, Origin::Flag("--sources"));
        let model = settings.model.unwrap();
        assert_eq!(model.value, "large");
        assert_eq!(model.origin, Origin::Env("LLM_MODEL"));
    }

    #[test]
    fn keys_in_files_are_refused() {
        let path = file("[model]\napi_key = \"sk-not-real\"\n");
        let error = Settings::load(Some(&path), env(&[]), Flags::default()).unwrap_err();
        assert!(matches!(error, ConfigError::KeyInFile { .. }));
    }

    #[test]
    fn secrets_stay_hidden_in_debug_output() {
        let settings = Settings::load(
            None,
            env(&[("LLM_API_KEY", "sk-not-real")]),
            Flags::default(),
        )
        .unwrap();
        let shown = format!("{settings:?}");
        assert!(shown.contains("Secret(hidden)"));
        assert!(!shown.contains("sk-not-real"));
        assert_eq!(settings.api_key.unwrap().expose(), "sk-not-real");
    }

    #[test]
    fn mistakes_are_reported() {
        let typo = file("embeder = \"minilm\"\n");
        let error = Settings::load(Some(&typo), env(&[]), Flags::default()).unwrap_err();
        assert!(matches!(error, ConfigError::Parse { .. }));
        let error =
            Settings::load(None, env(&[("LUMEN_SOURCES", "four")]), Flags::default()).unwrap_err();
        assert_eq!(
            error.to_string(),
            "LUMEN_SOURCES must be a whole number, not \"four\""
        );
    }
}
