use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch09-states"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Connecting { attempt: 1 }
Connecting { attempt: 2 }
Connected { session: \"session-2\" }
Connected { session: \"session-2\" }
session: Some(\"session-2\")
Connecting { attempt: 1 }, session None
";
