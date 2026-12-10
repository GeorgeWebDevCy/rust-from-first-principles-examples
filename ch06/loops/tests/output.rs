use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch06-loops"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Fog Ships Waves (3 words)
[\"fog\", \"ships\", \"waves\"]
[\"fog\", \"ships\", \"waves\", \"ships!\", \"waves!\"]
[\"1. fog\", \"2. ships\", \"3. waves\"]
";
