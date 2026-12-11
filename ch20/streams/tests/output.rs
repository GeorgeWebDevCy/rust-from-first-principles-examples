use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch20-streams"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "  1 | fog
  2 | ships
  3 | gulls
3 lines, 34 bytes written to a Vec
  1 | harbour
14 bytes went to standard output
read 4: \"0123\"
read 4: \"4567\"
read 2: \"89\"
io::copy moved 6 bytes
";
