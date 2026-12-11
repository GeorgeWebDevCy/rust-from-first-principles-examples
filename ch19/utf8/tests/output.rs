use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-utf8"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "       fog: len  3, chars().count() 3
      café: len  5, chars().count() 4
        €5: len  4, chars().count() 2
  Ὀδυσσεύς: len 17, chars().count() 8
         🦀: len  4, chars().count() 1
'€' is U+20AC, encoded as [E2, 82, AC] (3 bytes)
bytes: [110, 97, 195, 175, 118, 101]
chars: ['n', 'a', 'ï', 'v', 'e']
char_indices: [(0, 'n'), (1, 'a'), (2, 'ï'), (4, 'v'), (5, 'e')]
&word[0..2] = \"na\"
is_char_boundary(3) = false
word.get(0..3) = None
word.get(0..4) = Some(\"naï\")
first three chars: \"naï\"
from_utf8: incomplete utf-8 byte sequence from index 3; lossy: caf�
valid UTF-8: café
tab:	| quote:\" | e-acute:é
C:\\books\\\"draft\".txt
[71, 73, 70, 56]
";
