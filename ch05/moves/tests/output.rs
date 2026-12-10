use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch05-moves"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "b = lighthouse
b = lighthouse, c = lighthouse
length = 10
Hello, Ada!
Hello, Ada! has 11 bytes
";
