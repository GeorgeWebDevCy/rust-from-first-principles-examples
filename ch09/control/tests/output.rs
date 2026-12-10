use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch09-control"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "3 2 1 (stack now empty: true)
\"3, 4\" -> Ok((3, 4))
\"3;4\" -> Err(\"no comma in \\\"3;4\\\"\")
\"x, 4\" -> Err(\"bad x: \\\"x\\\"\")
success: 200
3 passes
";
