use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch21-shared"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "owners: 1
owners: 3
same style: true
\"Fog over the harbour.\" in Serif 11
\"The ships go out.\" in Serif 11
owners: 1
dropping the Serif style
all owners gone
a = [1, 2, 3, 4], b = [1, 2, 3]
a = [1, 2, 3, 4, 5], owners of a: 1
3 copies of \"harbour\", 4 owners
";
