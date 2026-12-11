use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch20-files"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "read 10 bytes: \"fog\\nships\\n\"
1: fog
2: ships
3: gulls
report: 8893 bytes
missing.txt: not found
first line: \"fog\"
cleaned up: true
";
