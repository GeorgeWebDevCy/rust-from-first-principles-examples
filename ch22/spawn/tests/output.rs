use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch22-spawn"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "main carries on while the thread works
sum: 500000500000
thread 0: FOG
thread 1: HARBOUR
thread 2: SHIPS
the thread panicked; main carries on
words: 8 + 11 = 19
line lengths: [20, 16, 29, 22]
";
