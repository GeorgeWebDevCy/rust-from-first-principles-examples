use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch05-collections"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "left and right
Ada, Some(\"Margaret\"), left: [\"Grace\", \"Linus\"]
replaced Grace; now [\"Barbara\", \"Linus\"]
hello Barbara
hello Linus
";
