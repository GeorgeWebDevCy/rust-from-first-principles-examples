use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch11-files"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Metres(8848.86) is 8.85 km or 29032 ft
Celsius: 21.50
Fahrenheit: 70.70
Kelvin: 294.65
";
