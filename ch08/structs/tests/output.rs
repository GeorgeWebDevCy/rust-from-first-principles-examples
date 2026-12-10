use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch08-structs"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Lighthouse Keeping by A. Keeper, 220 pages
Book { title: \"The Fog\", author: \"A. Keeper\", pages: 220, in_print: true }
same book? false
Rgb(255, 165, 0): red 255, green 165, blue 0
8.5 metres; Unknown
Book {
    title: \"Lighthouse Keeping\",
    author: \"A. Keeper\",
    pages: 220,
    in_print: true,
}
";
