use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch25-declarative"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "square!(7) = 49
square!(2 + 3) = 25
Hello!
Hello, harbour!
map! made 2 entries: [\"Ada\", \"Grace\"]
largest!(3, 9, 4, 7) = 9
Metres(400.0) in Seconds(52.5): 7.62 m/s
Rising is called \"Rising\"
High is called \"High\"
Falling is called \"Falling\"
Low is called \"Low\"
";
