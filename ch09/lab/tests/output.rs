use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen-query"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn query(text: &str) -> String {
    let output = run(&[text, "data/sample.txt", "data/second.txt", "data/storm.txt"]);
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

const SAMPLE: &str =
    "  data/sample.txt: A lighthouse keeper counts the ships. The keeper counts the waves,\n";
const SECOND: &str =
    "  data/second.txt: Morning comes. The fog lifts from the harbour and the ships go out.\n";
const STORM: &str =
    "  data/storm.txt: A storm rolls in from the sea. No ships leave the harbour tonight,\n";

#[test]
fn and_not() {
    assert_eq!(
        query("fog NOT keeper"),
        format!("query: (fog AND NOT keeper)\n{SECOND}1 of 3 documents match\n")
    );
}

#[test]
fn grouping() {
    assert_eq!(
        query("(gulls OR harbour) NOT storm"),
        format!(
            "query: ((gulls OR harbour) AND NOT storm)\n{SAMPLE}{SECOND}2 of 3 documents match\n"
        )
    );
}

#[test]
fn storm_only() {
    assert_eq!(
        query("ships AND NOT fog"),
        format!("query: (ships AND NOT fog)\n{STORM}1 of 3 documents match\n")
    );
}

#[test]
fn bad_queries_exit_with_2() {
    for text in ["fog AND", "gulls )", "(fog", ""] {
        let output = run(&[text, "data/sample.txt"]);
        assert_eq!(output.status.code(), Some(2), "{text:?}");
    }
    let output = run(&["fog AND"]);
    assert_eq!(output.status.code(), Some(2));
    let output = run(&["fog AND", "data/sample.txt"]);
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "lumen: bad query: the query ends too early\n"
    );
}
