use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch21-arena"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "path: books/rust/notes
after rename: books/rust-book/notes
under books: [\"books/rust-book\", \"books/rust-book/notes\", \"books/drafts\"]
drafts is FolderId(3), with parent Some(FolderId(0))
";
