use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch21-trees"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "path: books/rust/notes
rust: 2 strong, 1 weak
children of books: 1
dropping books
dropping rust
dropping notes
tree dropped
a: 2 strong, b: 2 strong
end of main: a and b were never dropped
";
