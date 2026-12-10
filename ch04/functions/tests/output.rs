use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ch04-functions"))
        .args(args)
        .output()
        .unwrap()
}

const START: &str = "Hello, Ada!
7 squared is 49
Some(2) None
0 55 100
";

#[test]
fn parses_the_default_number() {
    let output = run(&[]);
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, format!("{START}parsed 12\n"));
}

#[test]
fn fail_never_returns() {
    let output = run(&["x"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), START);
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "error: expected a whole number\n"
    );
}
