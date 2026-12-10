use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch13-associated"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "10 ft = 3.05 m
a marathon is 26.22 mi
4.50 mi
15840.00 ft
3... 2... 1... lift-off
21.5 °C and -4.0 °C
";
