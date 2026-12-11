use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch25-procedural"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str =
    "[(\"name\", \"String\"), (\"tonnes\", \"u32\"), (\"ports\", \"Vec<&'static str>\")]
name: \"Kittiwake\"
tonnes: 1200
ports: [\"Harbour\", \"Lighthouse Point\"]
[(\"left\", \"T\"), (\"right\", \"T\")]
left: 'a'
right: 'z'
-> fuel_needed
<- fuel_needed returned 0
-> fuel_needed
<- fuel_needed returned 1300
-> parse_depth
<- parse_depth returned Ok(12)
-> parse_depth
<- parse_depth returned Err(ParseIntError { kind: InvalidDigit })
[89, 50, 4e, 47]
";
