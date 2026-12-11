use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch26-pointers"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "depth through the reader: 13
null? true
as_ref: None
total of 4 tides: 15.5
size of one f64: 8 bytes
after swap: a = \"harbour\", b = \"fog\"
halves: [10, 2] [30, 4, 5, 6]
numbers: [10, 2, 30, 4, 5, 6]
";
