use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch31-attention"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "shapes: x [4, 4], q [4, 4]
attention weights (each row adds up to 1):
      the: [0.23, 0.27, 0.24, 0.27]
    ferry: [0.1, 0.41, 0.09, 0.4]
     left: [0.2, 0.22, 0.36, 0.22]
  harbour: [0.1, 0.4, 0.09, 0.41]
output for \"harbour\": [0.7, 0.12, 0.12, 0.71]
with a causal mask, no token sees later ones:
      the: [1.0, 0.0, 0.0, 0.0]
    ferry: [0.19, 0.81, 0.0, 0.0]
     left: [0.26, 0.28, 0.46, 0.0]
  harbour: [0.1, 0.4, 0.09, 0.41]
";
