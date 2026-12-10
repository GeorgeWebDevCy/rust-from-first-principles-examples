use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch06-shared"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Lighthouse Keeping / Lighthouse Keeping / Lighthouse Keeping
18 characters, first word \"Lighthouse\"
43 43 42
longest word has 5 bytes; still have [\"fog\", \"ships\"]
";
