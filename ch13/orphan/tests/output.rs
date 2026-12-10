use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch13-orphan"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "FOG AHEAD!
3 ITEMS: [1, 2, 3]!
\"3.25\", length 4
\"λ\", length 1
fog,ships,gulls
\"fog,ships,gulls\", length 15
";
