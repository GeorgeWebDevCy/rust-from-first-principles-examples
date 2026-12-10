use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch08-visibility"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Ok(())
Ok(())
Err(\"cannot withdraw 500 from a balance of 70\")
Err(\"cannot deposit -5\")
Ada has 70
";
