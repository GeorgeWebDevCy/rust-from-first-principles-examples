use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch10-libraries"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "a.conf: Config { retries: 3, timeout: 20 }
b.conf: cannot load b.conf: line 2: not a number: invalid digit found in string
c.conf: c.conf: retries must be at least 1
---
cannot load b.conf

Caused by:
    0: line 2: not a number
    1: invalid digit found in string
";
