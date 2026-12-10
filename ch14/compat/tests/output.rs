use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch14-compat"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "memory:   [\"42\", \"λ\", \"fog lifts\", \"ships out\"]
shouting: [\"FOG LIFTS\", \"SHIPS OUT\"]
";
