//! A small client for the *chat-completions* protocol: JSON over HTTP, which most
//! model servers accept, local ones included. It sends a conversation and reads
//! the model's reply, whole or streamed as it's written, with tools and
//! structured output.
//!
//! The server, model and key come from the environment, so the same program
//! works with any server that speaks the protocol:
//!
//! - `LLM_BASE_URL`: the API's address, such as `http://localhost:11434/v1`
//!   (the default, where a local server commonly listens);
//! - `LLM_MODEL`: the model's name on that server (required);
//! - `LLM_API_KEY`: a key, for servers that need one (never printed or logged);
//! - `LLM_REASONING_EFFORT`: for models that think before answering, how much.

mod client;
mod error;
#[cfg(feature = "fake")]
pub mod fake;
mod message;
mod sse;

pub use client::{Chat, Client, Reply, Usage};
pub use error::LlmError;
pub use message::{FunctionCall, Message, Role, Tool, ToolCall};
pub use sse::Events;
