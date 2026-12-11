use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch22-sharing"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "thread 0 sees 20 bytes
thread 1 sees 20 bytes
thread 2 sees 20 bytes
owners now: 1
[(\"and\", 2), (\"fog\", 2), (\"gulls\", 1), (\"ships\", 2)]
thread failed: true
poisoned: true
the data is still there: [1, 2, 3, 4]
readers saw [\"Serif\", \"Serif\", \"Serif\"]
after the write: Serif Bold
";
