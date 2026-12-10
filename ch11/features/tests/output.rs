use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch11-features"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

// Integration tests are built with the package's features, so this test checks
// whichever build is being tested.
const EXPECTED: &str = if cfg!(feature = "loud") {
    "HELLO, LUMEN!\nTHE LOUD FEATURE IS ON\n"
} else {
    "hello, Lumen\nthe loud feature is off\n"
};
