use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch16-capture"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "42 5 17
is_big(12)? true  limit is still 10
count = 2
taken = lumen
HELLO
6 7  outer total is still 5
fog: 4 retries
sizes: double 0, is_big 8, shout 24
";
