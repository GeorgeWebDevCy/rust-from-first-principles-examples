use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen-errors"))
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap()
}

fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes).unwrap()
}

#[test]
fn searches_as_before() {
    let output = run(&[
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
fn reports_each_error_with_its_exit_code() {
    let cases: [(&[&str], i32, &str); 4] = [
        (&["fog"], 2, "lumen: usage: lumen <query> <file>...\n"),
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
        let output = run(args);
        assert_eq!(output.status.code(), Some(code), "{args:?}");
        assert!(output.stdout.is_empty());
        assert_eq!(text(output.stderr), message);
    }
}

#[test]
fn a_missing_file_names_the_file_and_the_cause() {
    let output = run(&["fog", "data/sample.txt", "data/missing.txt"]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(output.stderr);
    assert!(stderr.starts_with("lumen: cannot read data/missing.txt: "));
    assert!(stderr.trim_end().ends_with("(os error 2)"));
}
