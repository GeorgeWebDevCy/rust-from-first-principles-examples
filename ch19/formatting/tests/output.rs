use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch19-formatting"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "|fog     |   3|  0.50|***fog***|
|harbour |  12|  0.12|*harbour*|
|ships   |   7|  1.00|**ships**|
[    42] [    5] [0.333]
[cafe  ] 4 chars
[café  ] 4 chars
[café ] 5 chars
[咖啡    ] 2 chars
\"tab\\there, quote\\\" and \\u{7}\"
file name: Some(\"ch19.md\")
extension: Some(\"md\")
as text: books/rust/ch19.md
valid Unicode: notes.txt
";
