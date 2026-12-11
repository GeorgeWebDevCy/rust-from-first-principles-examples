//! Runs the program against the fake server's streamed reply.
use std::process::Command;

use ch32_llm::fake::{FakeReply, FakeServer};

#[test]
fn pieces_add_up_to_the_answer() {
    let server = FakeServer::start(vec![FakeReply::streamed(&[
        "The lamp turns. ",
        "Its beam sweeps the water. ",
        "Then dark, then light again.",
    ])]);
    let output = Command::new(env!("CARGO_BIN_EXE_ch32-stream"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "The lamp turns. Its beam sweeps the water. Then dark, then light again.\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.starts_with("first piece after "), "{stderr}");
    assert!(stderr.contains("; 3 tokens in "), "{stderr}");
    assert_eq!(server.requests()[0]["stream"], true);
}

#[test]
fn a_stream_cut_short_is_an_error() {
    // Chunks but no "[DONE]": the server stopped in the middle.
    let chunk = serde_json::json!({"choices": [{"index": 0, "delta": {"content": "The"}}]});
    let server = FakeServer::start(vec![FakeReply::Json(chunk)]);
    let output = Command::new(env!("CARGO_BIN_EXE_ch32-stream"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
}
