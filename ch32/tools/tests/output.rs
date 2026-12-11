//! Runs the tool loop against the fake server, which plays the model's part.
use std::process::Command;

use ch32_llm::fake::{FakeReply, FakeServer};
use serde_json::json;

fn run(replies: Vec<FakeReply>) -> (FakeServer, std::process::Output) {
    let server = FakeServer::start(replies);
    let output = Command::new(env!("CARGO_BIN_EXE_ch32-tools"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .output()
        .unwrap();
    (server, output)
}

#[test]
fn tools_run_until_the_model_answers() {
    let (server, output) = run(vec![
        FakeReply::tool_call("c1", "search", json!({"word": "fog"})),
        FakeReply::tool_call("c2", "read", json!({"name": "keeper"})),
        FakeReply::text("Fog is in harbour, fields and keeper; the keeper lights the lamp."),
    ]);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "-> search({\"word\":\"fog\"}) = harbour, fields, keeper\n\
         -> read({\"name\":\"keeper\"}) = The keeper lights the lamp when the fog comes in from the sea.\n\
         Fog is in harbour, fields and keeper; the keeper lights the lamp.\n"
    );
    let last = &server.requests()[2]["messages"];
    // System, user, then a call and its result for each round.
    assert_eq!(last.as_array().unwrap().len(), 6);
    assert_eq!(last[2]["tool_calls"][0]["id"], "c1");
    assert_eq!(last[3]["role"], "tool");
    assert_eq!(last[3]["tool_call_id"], "c1");
    assert_eq!(last[3]["content"], "harbour, fields, keeper");
}

#[test]
fn mistakes_go_back_to_the_model() {
    let (server, output) = run(vec![
        FakeReply::tool_call("c1", "delete", json!({"name": "log"})),
        FakeReply::tool_call("c2", "read", json!({"title": "log"})),
        FakeReply::text("I couldn't read it."),
    ]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(
        stdout.contains("= error: there is no tool named \"delete\""),
        "{stdout}"
    );
    assert!(
        stdout.contains("= error: bad arguments: missing field `name`"),
        "{stdout}"
    );
    assert_eq!(server.requests().len(), 3);
}

#[test]
fn a_model_that_never_answers_is_stopped() {
    let call = || FakeReply::tool_call("c", "search", json!({"word": "fog"}));
    let (_, output) = run((0..5).map(|_| call()).collect());
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "tools: no answer after 5 rounds of tool calls\n"
    );
}
