use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch08-builder"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "SearchOptions { limit: 0, case_sensitive: false, whole_words: false }
SearchOptions { limit: 10, case_sensitive: false, whole_words: false }
SearchOptions { limit: 3, case_sensitive: true, whole_words: true }
";
