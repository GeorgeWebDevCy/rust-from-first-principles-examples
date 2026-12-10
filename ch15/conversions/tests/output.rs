use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch15-conversions"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str =
    "Rgb { red: 255, green: 136, blue: 0 } == Rgb { red: 255, green: 136, blue: 0 }? true
42 -> Percent(42)
100 -> Percent(100)
101 -> error: 101 is not between 0 and 100
-5 -> error: -5 is not between 0 and 100
50.try_into() -> Ok(Percent(50))
\"75%\".parse() -> Ok(Percent(75))
\"250%\".parse() -> Err(\"250 is not between 0 and 100\")
\"lots\".parse() -> Err(\"not a number: \\\"lots\\\"\")
Settings { verbose: false, retries: 3, name: \"\", format: Text }
Json
1 4 4
Some(\"md\") None
rope: Some(12), nets: None
";
