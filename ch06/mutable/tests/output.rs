use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch06-mutable"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "count = 2
[75, 90, 97]
lighthouse!
total = 21
first is Ada
[\"Ada\", \"Grace\"]
";
