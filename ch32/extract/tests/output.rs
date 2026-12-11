//! Runs the program against the fake server, including a bad first reply.
use std::process::Command;

use ch32_llm::fake::{FakeReply, FakeServer};

fn run(replies: Vec<FakeReply>) -> (FakeServer, std::process::Output) {
    let server = FakeServer::start(replies);
    let output = Command::new(env!("CARGO_BIN_EXE_ch32-extract"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .output()
        .unwrap();
    (server, output)
}

#[test]
fn a_bad_reply_gets_a_second_chance() {
    let (server, output) = run(vec![
        FakeReply::text(r#"{"vessel": "ferry", "heading": "northward", "hour": 4}"#),
        FakeReply::text(r#"{"vessel": "ferry", "heading": "north", "hour": 4}"#),
        FakeReply::text(r#"{"vessel": "fishing boat", "heading": "south", "hour": 22}"#),
        FakeReply::text(r#"{"vessel": "tanker", "heading": "west", "hour": 12}"#),
    ]);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "04:00  ferry          North\n\
         22:00  fishing boat   South\n\
         12:00  tanker         West\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("attempt 1: unknown variant `northward`"),
        "{stderr}"
    );
    let requests = server.requests();
    assert_eq!(requests.len(), 4);
    assert_eq!(requests[0]["response_format"]["type"], "json_schema");
    // The retry carries the bad reply and the reason it was refused.
    let retry = requests[1]["messages"].as_array().unwrap();
    assert_eq!(retry.len(), 4);
    assert!(retry[3]["content"].as_str().unwrap().contains("not valid"));
}

#[test]
fn two_bad_replies_are_a_failure() {
    let (_, output) = run(vec![
        FakeReply::text("The ferry, at four."),
        FakeReply::text(r#"{"vessel": "ferry", "heading": "north", "hour": 28}"#),
        FakeReply::text(r#"{"vessel": "fishing boat", "heading": "south", "hour": 22}"#),
        FakeReply::text(r#"{"vessel": "tanker", "heading": "west", "hour": 12}"#),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("attempt 2: hour 28 is not between 0 and 23"),
        "{stderr}"
    );
    assert!(stderr.contains("extract: no valid sighting in"), "{stderr}");
    // The other entries still came out.
    assert_eq!(String::from_utf8(output.stdout).unwrap().lines().count(), 2);
}
