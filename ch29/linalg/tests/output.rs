use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch29-linalg"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "solution: [2.000000, 3.000000, -1.000000]
check, a · x: [8.000000, -11.000000, -3.000000]
singular system: None
fit: level = 6.700 + 3.067 × (year − 2015)
fit on raw years: level = -6172.633333 + 3.066667 × year
that predicts 6.700000000254 mm for 2015; the first fit says 6.700000000000
largest residual: 0.900 mm
R²: 0.9979
predicted for 2030: 52.7 mm
at 0, 5 and 10 years: [6.70, 22.03, 37.37]
";
