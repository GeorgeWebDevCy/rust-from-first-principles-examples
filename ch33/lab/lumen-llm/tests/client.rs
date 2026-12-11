//! The client against the fake server: no model, no network beyond this machine.
use lumen_llm::fake::{FakeReply, FakeServer};
use lumen_llm::{Chat, Client, LlmError, Message, Tool};
use serde_json::json;

fn chat() -> Chat {
    Chat::new(vec![
        Message::system("Answer briefly."),
        Message::user("Why is the sea salty?"),
    ])
}

#[tokio::test]
async fn a_reply_is_read_and_the_request_recorded() {
    let server = FakeServer::start(vec![FakeReply::text("Rivers carry salt into it.")]);
    let client = Client::new(server.url(), "test-model").unwrap();
    let reply = client.chat(&chat().temperature(0.0)).await.unwrap();
    assert_eq!(reply.message.content(), "Rivers carry salt into it.");
    assert_eq!(reply.finish_reason, "stop");
    assert_eq!(reply.usage.unwrap().completion_tokens, 10);
    let sent = &server.requests()[0];
    assert_eq!(sent["model"], "test-model");
    assert_eq!(sent["messages"][1]["content"], "Why is the sea salty?");
    assert_eq!(sent["temperature"], 0.0);
    assert!(sent.get("tools").is_none());
}

#[tokio::test]
async fn busy_servers_are_retried_and_other_errors_are_not() {
    let server = FakeServer::start(vec![
        FakeReply::Status(429, String::from("slow down")),
        FakeReply::Status(503, String::from("overloaded")),
        FakeReply::text("At last."),
        FakeReply::Status(404, String::from("model 'nope' not found")),
    ]);
    let client = Client::new(server.url(), "test-model").unwrap();
    let reply = client.chat(&chat()).await.unwrap();
    assert_eq!(reply.message.content(), "At last.");
    assert_eq!(server.requests().len(), 3);
    let error = client.chat(&chat()).await.unwrap_err();
    assert!(matches!(error, LlmError::Status { status: 404, .. }));
    assert_eq!(
        error.to_string(),
        "the server answered 404: model 'nope' not found"
    );
}

#[tokio::test]
async fn retries_give_up() {
    let busy = || FakeReply::Status(429, String::from("slow down"));
    let server = FakeServer::start(vec![busy(), busy(), busy()]);
    let client = Client::new(server.url(), "m").unwrap().with_retries(1);
    let error = client.chat(&chat()).await.unwrap_err();
    assert!(matches!(error, LlmError::Status { status: 429, .. }));
    assert_eq!(server.requests().len(), 2);
}

#[tokio::test]
async fn tool_calls_come_back_as_calls() {
    let server = FakeServer::start(vec![FakeReply::tool_call(
        "call_1",
        "count",
        json!({"word": "fog"}),
    )]);
    let client = Client::new(server.url(), "m").unwrap();
    let tool = Tool::function(
        "count",
        "Counts documents",
        json!({"type": "object", "properties": {"word": {"type": "string"}}}),
    );
    let reply = client.chat(&chat().tools(vec![tool])).await.unwrap();
    assert_eq!(reply.finish_reason, "tool_calls");
    assert_eq!(
        reply.message.tool_calls[0].function.arguments,
        r#"{"word":"fog"}"#
    );
    assert_eq!(
        server.requests()[0]["tools"][0]["function"]["name"],
        "count"
    );
}

#[tokio::test]
async fn a_stream_arrives_in_pieces() {
    let server = FakeServer::start(vec![FakeReply::streamed(&["Salt ", "from ", "rivers."])]);
    let client = Client::new(server.url(), "m").unwrap();
    let mut pieces = Vec::new();
    let reply = client
        .stream(&chat(), |piece| pieces.push(piece.to_string()))
        .await
        .unwrap();
    assert_eq!(pieces, ["Salt ", "from ", "rivers."]);
    assert_eq!(reply.message.content(), "Salt from rivers.");
    assert_eq!(reply.finish_reason, "stop");
    assert_eq!(reply.usage.unwrap().completion_tokens, 3);
    assert_eq!(server.requests()[0]["stream"], true);
}

#[tokio::test]
async fn an_unreachable_server_is_an_http_error() {
    // Nothing listens on port 9 of this machine (it's the "discard" port).
    let client = Client::new("http://127.0.0.1:9/v1", "m")
        .unwrap()
        .with_retries(0);
    let error = client.chat(&chat()).await.unwrap_err();
    assert!(matches!(error, LlmError::Http(_)));
}
