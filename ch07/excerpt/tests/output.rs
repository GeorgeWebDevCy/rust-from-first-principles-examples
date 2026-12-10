use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch07-excerpt"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Some(Excerpt { text: \"The fog comes in.\", line: 2 })
None
line 3: The gulls go on.
first word of that line: The
";
