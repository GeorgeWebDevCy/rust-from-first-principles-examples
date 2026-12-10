use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch05-copy"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "x = 5, y = 5
[90, 72, 85] [90, 72, 85]
Point { x: 1, y: 2 } Point { x: 1, y: 2 } 3
(7, \"seven\")
2 names, 3 copies
";
