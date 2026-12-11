use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-patterns"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "is_match: true
first: \"12/03/2026\" at 8..18
year 2026 month 03 day 12
year 2026 month 04 day 02
year 2026 month 04 day 19
Shipped 2026-03-12, returned 2026-04-02, reshipped 2026-04-19.
[\"Ὁ\", \"Ὀδυσσεύς\", \"καλῶς\"]
[\"fog\", \"ships\", \"gulls\", \"the harbour\"]
\"fog|mist\" compiled: Some(Match { start: 0, end: 4, string: \"mist\" })
\"(unclosed\": error: unclosed group
";
