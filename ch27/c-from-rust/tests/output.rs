use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch27-c-from-rust"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "tide_add(2, 40) = 42
abs(-7) = 7
average: 3.50 m
highest: Some(Reading { height: 4.75, hour: 18 })
highest of none: None
hours: [6, 12, 18]
vowels in \"harbour lights\": Ok(4)
with a NUL inside: true
Ok(\"made in C\") is 9 bytes, plus the NUL
size of Reading: 16 bytes
";
