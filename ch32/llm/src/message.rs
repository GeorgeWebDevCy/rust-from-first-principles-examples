//! The messages of a conversation, and the tools a model may ask to use.
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Who wrote a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Instructions from the application, which the model gives most weight.
    System,
    /// The person using the application.
    User,
    /// The model.
    Assistant,
    /// The result of a tool the model asked for.
    Tool,
}

/// One message. A model's message may carry tool calls instead of text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Message {
    pub role: Role,
    /// Servers send `null` or leave it out when a message is only tool calls.
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,
    /// For a tool's result: which call it answers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl Message {
    fn text(role: Role, content: impl Into<String>) -> Message {
        Message {
            role,
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    pub fn system(content: impl Into<String>) -> Message {
        Message::text(Role::System, content)
    }

    pub fn user(content: impl Into<String>) -> Message {
        Message::text(Role::User, content)
    }

    pub fn assistant(content: impl Into<String>) -> Message {
        Message::text(Role::Assistant, content)
    }

    /// The result of the tool call `id`, to send back to the model.
    pub fn tool_result(id: impl Into<String>, content: impl Into<String>) -> Message {
        Message {
            tool_call_id: Some(id.into()),
            ..Message::text(Role::Tool, content)
        }
    }

    /// The text, or "" for a message with none.
    pub fn content(&self) -> &str {
        self.content.as_deref().unwrap_or_default()
    }
}

/// A tool the model asked to use, and with what arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub function: FunctionCall,
}

/// The function and its arguments, as JSON text the model wrote. The text may
/// not be valid JSON, or not match the parameters: check it like any input.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionCall {
    pub name: String,
    pub arguments: String,
}

/// A tool offered to the model: its name, what it does, and its parameters as
/// a JSON Schema. The description is all the model knows about it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Tool {
    #[serde(rename = "type")]
    kind: &'static str,
    function: ToolFunction,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
struct ToolFunction {
    name: String,
    description: String,
    parameters: Value,
}

impl Tool {
    pub fn function(name: &str, description: &str, parameters: Value) -> Tool {
        Tool {
            kind: "function",
            function: ToolFunction {
                name: name.to_string(),
                description: description.to_string(),
                parameters,
            },
        }
    }

    pub fn name(&self) -> &str {
        &self.function.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn messages_serialise_without_empty_fields() {
        let value = serde_json::to_value(Message::user("Hello")).unwrap();
        assert_eq!(value, json!({"role": "user", "content": "Hello"}));
        let result = serde_json::to_value(Message::tool_result("call_1", "3")).unwrap();
        assert_eq!(
            result,
            json!({"role": "tool", "content": "3", "tool_call_id": "call_1"})
        );
    }

    #[test]
    fn a_reply_of_only_tool_calls_has_no_text() {
        let message: Message = serde_json::from_value(json!({
            "role": "assistant",
            "content": null,
            "tool_calls": [{"id": "c1", "type": "function",
                "function": {"name": "count", "arguments": "{\"word\":\"fog\"}"}}]
        }))
        .unwrap();
        assert_eq!(message.content(), "");
        assert_eq!(message.tool_calls[0].function.name, "count");
    }
}
