//! Lumen's configuration file, `lumen.toml`. It holds the settings a person
//! would otherwise repeat on every command: the embedder, how many passages
//! `--answer` gives the model, and which model to ask. Flags override the
//! file, and the `LLM_*` environment variables override its `[model]` section.
//! Keys never belong in it.
use std::error::Error;
use std::io;
use std::path::{Path, PathBuf};

use lumen_core::LumenError;
use lumen_llm::{Client, LlmError};
use serde::Deserialize;

use crate::Embedding;

/// What the file may contain. Every setting is optional, because a file sets
/// only what it wants to change, and unknown names are mistakes, not settings
/// to ignore.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub embedder: Option<Embedding>,
    #[serde(default)]
    pub answer: AnswerSection,
    #[serde(default)]
    pub model: ModelSection,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnswerSection {
    /// How many passages to give the model.
    pub sources: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSection {
    pub base_url: Option<String>,
    pub name: Option<String>,
    pub reasoning_effort: Option<String>,
    /// Read only so that a key in the file can be refused with a clear message.
    api_key: Option<toml::Value>,
}

/// Reads the configuration: the file `--config` names, else the one
/// `LUMEN_CONFIG` names, else `lumen.toml` in the current folder. A file named
/// on purpose must exist; the default one needn't.
pub fn load(flag: Option<&Path>) -> Result<Config, LumenError> {
    let (path, required) = match (flag, std::env::var_os("LUMEN_CONFIG")) {
        (Some(path), _) => (path.to_path_buf(), true),
        (None, Some(path)) => (PathBuf::from(path), true),
        (None, None) => (PathBuf::from("lumen.toml"), false),
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if !required && error.kind() == io::ErrorKind::NotFound => {
            return Ok(Config::default());
        }
        Err(source) => {
            return Err(LumenError::Read {
                path: path.display().to_string(),
                source,
            });
        }
    };
    let invalid = |source: Box<dyn Error + Send + Sync>| LumenError::Config {
        path: path.display().to_string(),
        source,
    };
    let config: Config = toml::from_str(&text).map_err(|error| invalid(error.into()))?;
    if config.model.api_key.is_some() {
        return Err(invalid(
            "it contains an API key; remove it, and set LLM_API_KEY instead".into(),
        ));
    }
    Ok(config)
}

/// The model client. Each `LLM_*` variable overrides the file; the key comes
/// only from `LLM_API_KEY`.
pub fn client(model: &ModelSection) -> Result<Client, LlmError> {
    let env = |name| std::env::var(name).ok();
    let base_url = env("LLM_BASE_URL")
        .or_else(|| model.base_url.clone())
        .unwrap_or_else(|| String::from("http://localhost:11434/v1"));
    let name = env("LLM_MODEL")
        .or_else(|| model.name.clone())
        .ok_or_else(|| {
            LlmError::Config(String::from(
                "set LLM_MODEL, or name a model in the [model] section of lumen.toml",
            ))
        })?;
    let effort = env("LLM_REASONING_EFFORT").or_else(|| model.reasoning_effort.clone());
    Ok(Client::new(&base_url, &name)?
        .with_api_key(env("LLM_API_KEY"))
        .with_reasoning_effort(effort))
}
