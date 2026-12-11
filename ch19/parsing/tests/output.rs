use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-parsing"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "trimmed: \"The fog lifts. The ships go out.\"
find(\"The\") = Some(0)
rfind(\"The\") = Some(15)
find(char::is_uppercase) = Some(0)
contains(\"ships\") = true
matches of \"he\": 2
sentences: [\"The fog lifts\", \"The ships go out\"]
words: 7
splitn(3, ' '): [\"The\", \"fog\", \"lifts. The ships go out.\"]
split_once(' '): Some((\"The\", \"fog lifts. The ships go out.\"))
split on two chars: [\"a\", \"b\", \"c\"]
strip_suffix: Some(\"chapter-19\")
strip_prefix: Some(\"19.md\")
number: Some(Ok(19))
line 2: width = 80
line 4: height = 24
line 5: error: \"blue\": invalid digit found in string
line 6: error: no '=' in \"depth\"
";
