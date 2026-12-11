use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch21-cells"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "f: 3
s: 1
f: 3
asked 3 times, 2 cached
try_borrow_mut while reading: true
after the reader is gone: [1, 2, 3, 4]
[\"message from logger 0\", \"message from logger 1\"]
title: The Lighthouse
title: The Lighthouse
";
