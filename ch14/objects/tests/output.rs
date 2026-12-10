use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch14-objects"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "circle of radius 1 with area 3.14
3 by 2 rectangle with area 6.00
circle of radius 0.5 with area 0.79
total area 9.93
2 by 2 rectangle with area 4.00
\"circle 2\" -> circle of radius 2 with area 12.57
\"rectangle 4 0.5\" -> 4 by 0.5 rectangle with area 2.00
\"triangle 3\" -> not a shape
\"circle wide\" -> not a shape
&Circle: 1 words, &dyn Shape: 2 words, Box<dyn Shape>: 2 words
";
