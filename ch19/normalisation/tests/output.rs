use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-normalisation"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "café == café: false
chars: 4 and 5
after NFC: true
NFD of café: ['c', 'a', 'f', 'e', '\\u{301}']
without accents: Creme brulee, Οδυσσευς
NFC:  ﬁle №5 ①
NFKC: file No5 1
naive split of the decomposed word: [\"cafe\"]
";
