use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch10-custom"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "ok: Config { retries: 3, timeout: 20 }
error: line 1: expected key=value
error: line 2: unknown key \"colour\"
error: line 2: not a number: invalid digit found in string
wait up to 60s
9 retries is too many
bad config: line 1: not a number: invalid digit found in string
";
