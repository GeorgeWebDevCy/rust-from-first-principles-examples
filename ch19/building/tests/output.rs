use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-building"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[fog x3] (len 8, capacity 32)
Hello, Ada!
Ada saw fog, ships, gulls
fogshipsgulls
------------
STRASSE
οδυσσευς
İstanbul: 8 chars; lower-cased, 9 chars
eq_ignore_ascii_case: true, false
unchanged: \"fog over the harbour\"
rebuilt:   \"fog over the harbour\"
color, harbor
";
