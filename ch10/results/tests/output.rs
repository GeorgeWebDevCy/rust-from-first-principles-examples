use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch10-results"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "\"8080\": port 8080
\" 443 \": port 443
\"99999\": number too large to fit in target type
\"http\": invalid digit found in string
\"\": cannot parse integer from empty string
Ok(81)
8080
Some(22) None
true
Ok((\"localhost\", 8080))
Err(\"\\\"localhost\\\" has no ':'\")
Err(\"bad port \\\"web\\\": invalid digit found in string\")
";
