//! Runs the program against the fake server, so the test needs no model.
use std::process::Command;

use ch32_llm::fake::{FakeReply, FakeServer};

fn ask(server: Option<&FakeServer>, question: &str) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ch32-ask"));
    command
        .arg(question)
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT");
    match server {
        Some(server) => command
            .env("LLM_BASE_URL", server.url())
            .env("LLM_MODEL", "test-model"),
        None => command.env_remove("LLM_MODEL"),
    };
    command.output().unwrap()
}

#[test]
fn prints_the_answer_and_its_tokens() {
    let server = FakeServer::start(vec![FakeReply::text(
        "So that sailors can tell which lighthouse they see.",
    )]);
    let output = ask(Some(&server), "Why the patterns?");
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "So that sailors can tell which lighthouse they see.\n\
         [test-model: 20 tokens in, 10 out]\n"
    );
    let sent = &server.requests()[0];
    assert_eq!(sent["messages"][0]["role"], "system");
    assert_eq!(sent["messages"][1]["content"], "Why the patterns?");
    assert_eq!(sent["max_tokens"], 200);
}

#[test]
fn a_missing_model_is_explained() {
    let output = ask(None, "Hello?");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "ask: set LLM_MODEL to the name of a model on the server\n"
    );
}

#[test]
fn server_errors_are_reported() {
    let server = FakeServer::start(vec![FakeReply::Status(
        404,
        String::from("model \"test-model\" not found"),
    )]);
    let output = ask(Some(&server), "Hello?");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "ask: the server answered 404: model \"test-model\" not found\n"
    );
}
