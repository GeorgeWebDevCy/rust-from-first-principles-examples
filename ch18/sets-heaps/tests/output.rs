use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch18-sets-heaps"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "in order of first appearance: [\"fog\", \"ships\", \"gulls\", \"harbour\"]
in both: [\"Edsger\", \"Grace\"]
either: [\"Ada\", \"Alan\", \"Barbara\", \"Edsger\", \"Grace\"]
only in team one: [\"Ada\", \"Alan\"]
first alphabetically: Some(\"Ada\")
next job: Some(\"fix outage\")
fix outage (9); review code (5); send report (2); 
soonest deadline: day 3
top 3: [99, 95, 87]
";
