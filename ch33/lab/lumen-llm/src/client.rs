//! Sending a conversation and reading the reply.
use std::fmt;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::error::LlmError;
use crate::message::{Message, Role, Tool};
use crate::sse::Events;

/// A connection to one model on one server.
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    model: String,
    api_key: Option<String>,
    reasoning_effort: Option<String>,
    retries: u32,
}

/// Shows everything but the key, so a client can be logged or printed safely.
impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &self.api_key.as_ref().map(|_| "(hidden)"))
            .field("reasoning_effort", &self.reasoning_effort)
            .finish()
    }
}

/// A request: the conversation so far and how to answer it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Chat {
    messages: Vec<Message>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    seed: Option<u64>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<Tool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<Value>,
}

impl Chat {
    pub fn new(messages: Vec<Message>) -> Chat {
        Chat {
            messages,
            ..Chat::default()
        }
    }

    pub fn temperature(mut self, temperature: f32) -> Chat {
        self.temperature = Some(temperature);
        self
    }

    /// The most tokens the reply may have; a reply cut off here ends with
    /// `finish_reason` "length".
    pub fn max_tokens(mut self, max_tokens: u32) -> Chat {
        self.max_tokens = Some(max_tokens);
        self
    }

    /// Asks for repeatable sampling. Servers may ignore it.
    pub fn seed(mut self, seed: u64) -> Chat {
        self.seed = Some(seed);
        self
    }

    pub fn tools(mut self, tools: Vec<Tool>) -> Chat {
        self.tools = tools;
        self
    }

    /// Asks for a reply that is JSON matching `schema`.
    pub fn json_schema(mut self, name: &str, schema: Value) -> Chat {
        self.response_format = Some(json!({
            "type": "json_schema",
            "json_schema": {"name": name, "strict": true, "schema": schema},
        }));
        self
    }

    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    /// Adds a message, such as the model's reply or a tool's result.
    pub fn push(&mut self, message: Message) {
        self.messages.push(message);
    }
}

/// How many tokens a request used, as the server counted them.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
}

/// The model's answer.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub message: Message,
    /// "stop" when the model finished, "length" when `max_tokens` cut it off,
    /// "tool_calls" when it wants tools run.
    pub finish_reason: String,
    pub usage: Option<Usage>,
}

/// What the request body holds besides the `Chat`.
#[derive(Serialize)]
struct Body<'a> {
    model: &'a str,
    #[serde(flatten)]
    chat: &'a Chat,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    stream_options: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reasoning_effort: Option<&'a str>,
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Chunk {
    #[serde(default)]
    choices: Vec<ChunkChoice>,
    usage: Option<Usage>,
}

#[derive(Deserialize)]
struct ChunkChoice {
    delta: Delta,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Delta {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Vec<Value>,
}

impl Client {
    pub fn new(base_url: &str, model: &str) -> Result<Client, LlmError> {
        let http = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            // The longest wait for the next piece of a reply. A whole-request
            // timeout would cut off long answers that are still arriving.
            .read_timeout(Duration::from_secs(120))
            .build()?;
        Ok(Client {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            model: model.to_string(),
            api_key: None,
            reasoning_effort: None,
            retries: 2,
        })
    }

    /// A client configured by the `LLM_*` environment variables.
    pub fn from_env() -> Result<Client, LlmError> {
        let base_url = std::env::var("LLM_BASE_URL")
            .unwrap_or_else(|_| String::from("http://localhost:11434/v1"));
        let model = std::env::var("LLM_MODEL").map_err(|_| {
            LlmError::Config(String::from(
                "set LLM_MODEL to the name of a model on the server",
            ))
        })?;
        let mut client = Client::new(&base_url, &model)?;
        client.api_key = std::env::var("LLM_API_KEY").ok();
        client.reasoning_effort = std::env::var("LLM_REASONING_EFFORT").ok();
        Ok(client)
    }

    pub fn model(&self) -> &str {
        &self.model
    }

    /// The key to send as a bearer token, if the server needs one.
    pub fn with_api_key(mut self, api_key: Option<String>) -> Client {
        self.api_key = api_key;
        self
    }

    /// The `reasoning_effort` to ask for, for servers and models that think
    /// before answering.
    pub fn with_reasoning_effort(mut self, effort: Option<String>) -> Client {
        self.reasoning_effort = effort;
        self
    }

    /// How many times to retry a request the server was too busy for.
    pub fn with_retries(mut self, retries: u32) -> Client {
        self.retries = retries;
        self
    }

    fn body<'a>(&'a self, chat: &'a Chat, stream: bool) -> Body<'a> {
        Body {
            model: &self.model,
            chat,
            stream,
            stream_options: stream.then(|| json!({"include_usage": true})),
            reasoning_effort: self.reasoning_effort.as_deref(),
        }
    }

    /// Sends the request, retrying when the server is busy or failing, and
    /// returns a response with a success status.
    async fn send(&self, body: &Body<'_>) -> Result<reqwest::Response, LlmError> {
        let url = format!("{}/chat/completions", self.base_url);
        let mut attempt = 0;
        loop {
            let mut request = self.http.post(&url).json(body);
            if let Some(key) = &self.api_key {
                request = request.bearer_auth(key);
            }
            let outcome = request.send().await;
            let retry = match &outcome {
                Ok(response) => {
                    let status = response.status();
                    status == reqwest::StatusCode::TOO_MANY_REQUESTS || status.is_server_error()
                }
                Err(error) => error.is_connect() || error.is_timeout(),
            };
            if retry && attempt < self.retries {
                // Wait longer each time: 0.5 s, 1 s, 2 s...
                tokio::time::sleep(Duration::from_millis(500 << attempt)).await;
                attempt += 1;
                continue;
            }
            let response = outcome?;
            let status = response.status();
            if !status.is_success() {
                let body = response.text().await.unwrap_or_default();
                // Error pages can be long; the first part says what went wrong.
                let body: String = body.chars().take(300).collect();
                return Err(LlmError::Status {
                    status: status.as_u16(),
                    body,
                });
            }
            return Ok(response);
        }
    }

    /// Sends the conversation and waits for the whole reply.
    pub async fn chat(&self, chat: &Chat) -> Result<Reply, LlmError> {
        let response = self.send(&self.body(chat, false)).await?;
        let completion: Completion = serde_json::from_str(&response.text().await?)?;
        let Some(choice) = completion.choices.into_iter().next() else {
            return Err(LlmError::Protocol(String::from(
                "the server's reply has no choices",
            )));
        };
        Ok(Reply {
            message: choice.message,
            finish_reason: choice.finish_reason.unwrap_or_default(),
            usage: completion.usage,
        })
    }

    /// Sends the conversation and calls `on_text` with each piece of the reply
    /// as it arrives. Returns the whole reply at the end. Streamed tool calls
    /// aren't supported: use `chat` when offering tools.
    pub async fn stream(
        &self,
        chat: &Chat,
        mut on_text: impl FnMut(&str),
    ) -> Result<Reply, LlmError> {
        let mut response = self.send(&self.body(chat, true)).await?;
        let mut events = Events::new();
        let mut text = String::new();
        let mut finish_reason = String::new();
        let mut usage = None;
        while let Some(bytes) = response.chunk().await? {
            let data = events
                .push(&bytes)
                .map_err(|_| LlmError::Protocol(String::from("the stream is not UTF-8")))?;
            for data in data {
                if data == "[DONE]" {
                    return Ok(streamed(text, finish_reason, usage));
                }
                let chunk: Chunk = serde_json::from_str(&data)?;
                usage = chunk.usage.or(usage);
                for choice in chunk.choices {
                    if !choice.delta.tool_calls.is_empty() {
                        return Err(LlmError::Protocol(String::from(
                            "the model streamed tool calls; use chat for tools",
                        )));
                    }
                    if let Some(piece) = choice.delta.content {
                        on_text(&piece);
                        text.push_str(&piece);
                    }
                    if let Some(reason) = choice.finish_reason {
                        finish_reason = reason;
                    }
                }
            }
        }
        // The connection closed without "[DONE]": the reply may be cut short.
        Err(LlmError::Protocol(String::from(
            "the stream ended before the reply was complete",
        )))
    }
}

fn streamed(text: String, finish_reason: String, usage: Option<Usage>) -> Reply {
    Reply {
        message: Message {
            role: Role::Assistant,
            content: Some(text),
            tool_calls: Vec::new(),
            tool_call_id: None,
        },
        finish_reason,
        usage,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_body_holds_only_what_was_set() {
        let client = Client::new("http://localhost:1/v1/", "small").unwrap();
        let chat = Chat::new(vec![Message::user("Hi")]).temperature(0.0);
        let body = serde_json::to_value(client.body(&chat, false)).unwrap();
        assert_eq!(
            body,
            json!({"model": "small", "messages": [{"role": "user", "content": "Hi"}],
                   "temperature": 0.0})
        );
        assert_eq!(client.base_url, "http://localhost:1/v1");
        let streaming = serde_json::to_value(client.body(&chat, true)).unwrap();
        assert_eq!(streaming["stream"], true);
        assert_eq!(streaming["stream_options"]["include_usage"], true);
    }

    #[test]
    fn debug_output_hides_the_key() {
        let mut client = Client::new("http://localhost:1/v1", "small").unwrap();
        client.api_key = Some(String::from("secret-123"));
        let shown = format!("{client:?}");
        assert!(shown.contains("(hidden)"));
        assert!(!shown.contains("secret-123"));
    }
}
