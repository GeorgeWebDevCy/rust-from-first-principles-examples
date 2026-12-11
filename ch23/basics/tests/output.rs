use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch23-basics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "the future exists, but nothing has run
harbour after 10 ms
in turn: a after 150 ms, b after 150 ms
  at least 300 ms: true
together: a after 150 ms, b after 150 ms
  under 300 ms: true
task 1 after 10 ms
task 2 after 20 ms
task 3 after 30 ms
10,000 tasks slept 100 ms each, sum 49995000
  in well under a second: true
";
