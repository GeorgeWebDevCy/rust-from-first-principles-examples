use thiserror::Error;

/// Everything that can go wrong talking to a model server.
#[derive(Debug, Error)]
pub enum LlmError {
    /// A setting is missing or wrong.
    #[error("{0}")]
    Config(String),
    /// The request couldn't be sent or the reply couldn't be read.
    #[error("cannot reach the model server")]
    Http(#[from] reqwest::Error),
    /// The server answered with an error status: a wrong model name, a missing
    /// key, too many requests.
    #[error("the server answered {status}: {body}")]
    Status { status: u16, body: String },
    /// The reply wasn't the JSON the protocol describes.
    #[error("the server's reply is not in the expected format")]
    Decode(#[from] serde_json::Error),
    /// The server sent something the protocol doesn't allow here.
    #[error("{0}")]
    Protocol(String),
}
