use std::path::Path;
use std::process::{Command, Output};

/// Runs `lumen` from the workspace folder, so `data/...` paths work.
fn lumen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .output()
        .unwrap()
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

#[test]
fn searches_as_before() {
    let output = lumen(&[
        "fog NOT keeper",
        "data/sample.txt",
        "data/second.txt",
        "data/storm.txt",
    ]);
    assert!(output.status.success());
    assert_eq!(
        text(output.stdout),
        "query: (fog AND NOT keeper)\n  data/second.txt: Morning comes. The fog lifts from the harbour and the ships go out.\n1 of 3 documents match\n"
    );
}

#[test]
fn errors_keep_their_messages_and_exit_codes() {
    let cases: [(&[&str], i32, &str); 3] = [
        (
            &["(fog", "data/sample.txt"],
            2,
            "lumen: bad query: a '(' is never closed\n",
        ),
        (
            &["fog", "data/latin1.txt"],
            1,
            "lumen: cannot read data/latin1.txt: stream did not contain valid UTF-8\n",
        ),
        (
            &["fog", "data/blank.txt"],
            1,
            "lumen: every file was empty\n",
        ),
    ];
    for (args, code, message) in cases {
        let output = lumen(args);
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        assert_eq!(text(output.stderr), message);
    }
}

#[test]
fn clap_reports_usage_mistakes_with_code_2() {
    let output = lumen(&["fog"]);
    assert_eq!(output.status.code(), Some(2));
    assert!(text(output.stderr).contains("<FILES>..."));
}

#[test]
fn version_comes_from_the_workspace() {
    let output = lumen(&["--version"]);
    assert!(output.status.success());
    assert_eq!(text(output.stdout), "lumen 0.3.0\n");
}
