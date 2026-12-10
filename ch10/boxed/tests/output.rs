use std::path::Path;
use std::process::{Command, Output};

fn run(args: &[&str], limit: Option<&str>) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_ch10-boxed"));
    command
        .args(args)
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ch02"));
    match limit {
        Some(value) => command.env("WORD_LIMIT", value),
        None => command.env_remove("WORD_LIMIT"),
    };
    command.output().unwrap()
}

#[test]
fn counts_words() {
    let output = run(&["sample.txt"], None);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "sample.txt: 44 words\n"
    );
}

#[test]
fn errors_from_main_are_printed_with_debug() {
    let cases = [
        (
            &["sample.txt"][..],
            Some("10"),
            "Error: \"sample.txt has 44 words, over the limit of 10\"\n",
        ),
        (&[][..], None, "Error: \"usage: boxed <file>\"\n"),
        (
            &["sample.txt"][..],
            Some("ten"),
            "Error: ParseIntError { kind: InvalidDigit }\n",
        ),
    ];
    for (args, limit, expected) in cases {
        let output = run(args, limit);
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(String::from_utf8(output.stderr).unwrap(), expected);
    }
    let output = run(&["missing.txt"], None);
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .starts_with("Error: Os { code: 2, kind: NotFound")
    );
}
