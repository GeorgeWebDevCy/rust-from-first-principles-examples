//! Runs the evaluation against fake answers, some right and some wrong.
use std::process::Command;

use ch32_llm::fake::{FakeReply, FakeServer};

#[test]
fn scores_each_case_and_lists_failures() {
    let answers = [
        "366",
        "366",
        "365",
        "42",
        "42",
        "42",
        "9.11",
        "9.9",
        "9.9",
        "Carbon dioxide.",
        "CO2",
        "Oxygen.",
        "I don't know.",
        "There is no record of that.",
        "Fish soup.",
    ];
    let server = FakeServer::start(answers.iter().map(|a| FakeReply::text(a)).collect());
    let output = Command::new(env!("CARGO_BIN_EXE_ch32-evaluate"))
        .env("LLM_BASE_URL", server.url())
        .env("LLM_MODEL", "test-model")
        .env_remove("LLM_API_KEY")
        .env_remove("LLM_REASONING_EFFORT")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "2/3  leap year\n      failed: 365\n\
         3/3  addition\n\
         2/3  decimals\n      failed: 9.11\n\
         2/3  photosynthesis\n      failed: Oxygen.\n\
         2/3  no answer known\n      failed: Fish soup.\n\
         11/15 passed (73%)\n"
    );
    assert_eq!(server.requests().len(), 15);
}
