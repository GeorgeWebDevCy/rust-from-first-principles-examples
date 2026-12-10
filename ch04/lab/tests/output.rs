use std::process::{Command, Output};

fn calc(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_calc"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn evaluates_with_precedence() {
    let output = calc(&["1 + 2 * 3 - 8 / 4"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "1 + 2 * 3 - 8 / 4 = 5\n"
    );
}

#[test]
fn joins_separate_arguments() {
    let output = calc(&["2", "+", "3", "*", "4"]);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "2 + 3 * 4 = 14\n"
    );
}

#[test]
fn reports_errors_with_exit_code_1() {
    let output = calc(&["1 / 0"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "calc: division by zero\n"
    );
}

#[test]
fn needs_an_expression() {
    let output = calc(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "usage: calc <expression>, for example: calc \"2 + 3 * 4\"\n"
    );
}
