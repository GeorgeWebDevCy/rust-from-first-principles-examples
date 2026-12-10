use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch15-deref-drop"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[\"anchor\", \"fog\", \"lumen\", \"ships\"] len 4 first Some(\"anchor\")
contains \"fog\"? true
drop order:
  create a
  create b
  end of block
  drop b
  drop a
dropped early:
  create c
  drop c
  after drop(c)
log: [\"start working\", \"end working\", \"start failing\", \"end failing\"]
";
