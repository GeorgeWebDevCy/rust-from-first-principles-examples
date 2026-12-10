use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch11-modules"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "The Lighthouse Keeper (2026) lent to Ada
A Very Old Book is dated 1450
formats: [Paperback, Hardcover, Ebook]
fine: 60 cents
Full Paths
";
