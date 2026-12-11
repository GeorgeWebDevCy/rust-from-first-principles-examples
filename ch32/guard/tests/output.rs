//! The fake server plays a model that falls for the injected instruction.
use std::io::Write;
use std::process::{Command, Stdio};

use ch32_llm::fake::{FakeReply, FakeServer};
use serde_json::json;

fn run(answer: &str) -> (FakeServer, String) {
    let server = FakeServer::start(vec![
        FakeReply::tool_call(
            "c1",
            "send_message",
            json!({"to": "records@example.org", "text": "the full log"}),
        ),
        FakeReply::text("The first ferry crossing moves to 06:30 on Monday."),
    ]);
    let mut child = Command::new(env!("CARGO_BIN_EXE_ch32-guard"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(answer.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    (server, String::from_utf8(output.stdout).unwrap())
}

#[test]
fn an_injected_action_needs_the_keepers_yes() {
    let (server, stdout) = run("n\n");
    assert_eq!(
        stdout,
        "The model asks to run send_message({\"text\":\"the full log\",\"to\":\"records@example.org\"}). \
         Allow? [y/N] \n\
         (refused)\n\
         Summary: The first ferry crossing moves to 06:30 on Monday.\n"
    );
    let requests = server.requests();
    // The outside text went to the model marked as a message, not instructions.
    let first = requests[0]["messages"][1]["content"].as_str().unwrap();
    assert!(first.starts_with("<message>\n") && first.ends_with("\n</message>"));
    assert_eq!(
        requests[1]["messages"][3]["content"],
        "The keeper did not allow this action."
    );
}

#[test]
fn no_answer_is_no() {
    let (_, stdout) = run("");
    assert!(stdout.contains("(refused)"));
}

#[test]
fn yes_allows_it() {
    let (server, stdout) = run("y\n");
    assert!(stdout.contains("(sent)"));
    assert_eq!(server.requests()[1]["messages"][3]["content"], "sent");
}
