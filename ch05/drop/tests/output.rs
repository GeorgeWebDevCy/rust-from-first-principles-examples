use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch05-drop"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "end of inner block
  drop b
consume has c
  drop c
back in main
  drop d
  drop ignored
2 items; end of main
  drop list 1
  drop list 2
  drop e
  drop a
";
