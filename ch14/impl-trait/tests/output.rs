use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch14-impl-trait"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "evens: [0, 2, 4, 6, 8]
countdown: [3, 2, 1, 0]
Hello, Lumen!
numbers(false): [0, 2, 4, 6]
numbers(true): [3, 2, 1, 0]
1.5 2.25
fog ships
";
