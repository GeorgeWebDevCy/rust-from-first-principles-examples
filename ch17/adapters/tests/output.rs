use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch17-adapters"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "long, shouted: [\"OVER\", \"HARBOUR\", \"SHIPS\"]
2:the 3:harbour 4:and 
rope=4.5 lamp=12 map=3.25 
chain, rev: [8, 7, 3, 2, 1]
parsed: [42, 7, -3]
words: [\"fog\", \"over\", \"the\", \"harbour\"]
take_while: [2, 4]  skip_while: [9, 3, 12, 1]
step_by: [0, 2, 4, 6, 8]  differences: [2, 5, -6, 9, -11]
runs: a3 b1 c2 d4
";
