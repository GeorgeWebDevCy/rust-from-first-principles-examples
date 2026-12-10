use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch17-basics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Some(\"fog\")
Some(\"over\")
Some(\"harbour\")
None
fog over harbour 
3 18 7 30 180 70 
3 5 still have 2 names
adapter created, nothing doubled yet
  doubling 1
  doubling 2
  doubling 3
total = 12
Some(64)
";
