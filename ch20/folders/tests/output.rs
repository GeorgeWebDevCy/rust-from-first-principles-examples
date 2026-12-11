use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch20-folders"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "parent: Some(\"books/rust\")
file_stem: Some(\"ch20\")
with_extension: Some(\"ch20.html\")
components: [\"books\", \"rust\", \"ch20.md\"]
is_absolute: false
found a.txt
found notes/b.txt
found notes/old/c.txt
";
