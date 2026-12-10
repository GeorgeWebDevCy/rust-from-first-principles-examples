use std::process::Command;

#[test]
fn reports_each_score() {
    let output = Command::new(env!("CARGO_BIN_EXE_scores")).output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "90 passed: true\n42 passed: false\n67 passed: true\n"
    );
}
