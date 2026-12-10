use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch09-shapes"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "after three right turns: West
back to north? true
Circle { radius: 1.0 } has area 3.14
Rectangle { width: 3.0, height: 4.0 } has area 12.00
Triangle(3.0, 4.0, 5.0) has area 6.00
Low = 1
Medium = 5
High = 10
an enum of three shapes takes 32 bytes
";
