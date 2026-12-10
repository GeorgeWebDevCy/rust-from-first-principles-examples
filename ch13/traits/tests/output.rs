use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch13-traits"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "circle of radius 1.5 with area 7.07 (perimeter 9.42)
shape with area 6.00 (perimeter 10.00)
unit square with area 1.00 (perimeter 4.00)
circle larger than rectangle? true
Rectangle { width: 3.0, height: 2.0 } has area 6.00
tiles cover 4.0
area via Shape::area: 7.07
";
