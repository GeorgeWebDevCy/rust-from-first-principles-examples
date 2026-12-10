use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch15-comparison"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "\"Lumen\" == \"LUMEN (2nd printing)\"? true
conditions: new and worn
3 distinct tags
versions: 0.99.0 < 1.9.3 < 1.10.0
max priority: Urgent
tasks: page, outage, review, email
2.5 < NaN? false  NaN == NaN? false
sorted with total_cmp: [-1.0, 2.5, 9.75, NaN]
longest first: [\"harbour\", \"ships\", \"fog\"]
";
