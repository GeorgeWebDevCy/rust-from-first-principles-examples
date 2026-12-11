use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch22-atomics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "words seen: 12
longest line: 20 bytes
the worker stopped after at least one round: true
first set: Ok(())
second set: Err(\"Another\")
title: The Lighthouse
before the first use
(building the stop-word list)
stop words? [true, false, true]
";
