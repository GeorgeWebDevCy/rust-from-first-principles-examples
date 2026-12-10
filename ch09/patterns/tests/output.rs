use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch09-patterns"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "quit
move vertically to 7
move diagonally to 3
move to column 5
write nothing
write 4 bytes
a reddish colour
#008000
empty
just 4
4 then 9
4 ... 7 (4 values)
across 2, down 8
";
