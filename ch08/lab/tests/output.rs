use std::path::Path;
use std::process::{Command, Output};

fn data(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../ch02")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen-index"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn indexes_and_ranks_documents() {
    let (a, b) = (data("sample.txt"), data("second.txt"));
    let output = run(&["the", &a, &b]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "indexed 2 documents, 30 terms\n  10  {a} (44 words): A lighthouse keeper counts the ships. The keeper counts the waves,\n   3  {b} (13 words): Morning comes. The fog lifts from the harbour and the ships go out.\n"
        )
    );
}

#[test]
fn needs_a_word_and_a_file() {
    assert_eq!(run(&["the"]).status.code(), Some(2));
}
