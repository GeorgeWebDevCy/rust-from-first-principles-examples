use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch27-c-host"))
        .output()
        .unwrap();
    assert!(output.status.success());
    // C's stdio writes "\r\n" line endings on Windows; Rust's `println!` writes "\n".
    let stdout = String::from_utf8(output.stdout)
        .unwrap()
        .replace("\r\n", "\n");
    assert_eq!(stdout, EXPECTED);
}

const EXPECTED: &str = "Rust: calling the C code
C: added 11 words
C: \"fog\" counted 2 times
C: \"gulls\" counted 0 times
C: most common word: the
Rust: the C code added 11 words
";
