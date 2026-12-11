use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch31-tokenize"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "vocabulary: 43 tokens
\"The ferry left the harbour.\"
  tokens: [\"the\", \"ferry\", \"left\", \"the\", \"harbour\", \".\"]
  ids:    [23, 35, 41, 23, 32, 1]
  back:   \"the ferry left the harbour .\"
\"Harbours\"
  tokens: [\"harbour\", \"s\"]
  ids:    [32, 16]
  back:   \"harbour s\"
\"Ferrymen at the pier\"
  tokens: [\"ferry\", \"m\", \"e\", \"n\", \"at\", \"the\", \"[UNK]\", \"i\", \"er\"]
  ids:    [35, 12, 6, 13, 33, 23, 0, 10, 25]
  back:   \"ferry m e n at the i er\"
";
