use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch16-library"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "unwrap_or:
  (computing the default title)
unwrap_or_else:
Lumen Lumen
unwrap_or:
  (computing the default title)
unwrap_or_else:
  (computing the default title)
untitled untitled
Some(4) Err(\"bad port: invalid digit found in string\")
sort:        [\"Fog\", \"Ships\", \"anchor\", \"harbour\"]
sort_by_key: [\"anchor\", \"Fog\", \"harbour\", \"Ships\"]
sort_by:     [\"harbour\", \"anchor\", \"Ships\", \"Fog\"]
retain: [18, 42, 11]
  measuring fog
fog: 3
  measuring harbour
harbour: 7
fog: 3
split: [\"fog\", \"ships\", \"harbour\", \"gulls\"]
";
