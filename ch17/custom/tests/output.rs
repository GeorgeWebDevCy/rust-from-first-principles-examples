use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch17-custom"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "collatz(6): [6, 3, 10, 5, 16, 8, 4, 2, 1]
longest below 30 starts at 27: 112 numbers
Fog; Harbour Lights; Gulls; 3 songs, first Some(\"Fog\")
[\"FOG\", \"HARBOUR LIGHTS\", \"GULLS\"]
[\"T-3\", \"T-2\", \"T-1\"]
10 powers of ten fit in a u32, the last 1000000000
";
