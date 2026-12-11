use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch26-superpowers"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "first: 7
visits: 3
safe visits: 1
filled on another thread: \"tide\"
1.0 as bits: 0x3f800000
the same, safely: 0x3f800000
";
