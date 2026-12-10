use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch16-callbacks"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[\"Search clicked\", \"Search clicked\"], clicks = 2
steps(27) = 111, plus clicks = 113
steps(97) = 118, plus clicks = 120
steps(27) = 111, plus clicks = 113
steps(27) = 111, plus clicks = 113
computed 2 times for 4 lookups
";
