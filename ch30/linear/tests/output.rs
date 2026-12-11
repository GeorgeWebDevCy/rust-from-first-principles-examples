use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch30-linear"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "200 crossings, 2 features: [\"wind\", \"waves\"]
training on 160, testing on 40
minutes = 20.16 + 0.394 × wind + 2.876 × waves
first three predictions: [34.5, 28.8, 32.1]
and the real times:      [33.3, 29.1, 30.8]
mean absolute error: 1.07 minutes
R² on the test set: 0.934
R² on the training set: 0.932
predicted for 25 knots, 2.5 m: 37.2 minutes
";
