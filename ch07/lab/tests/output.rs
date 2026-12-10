use std::path::Path;
use std::process::{Command, Output};

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen-tokens"))
        .args(args)
        .output()
        .unwrap()
}

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../ch02/sample.txt")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn lists_every_match_with_its_position() {
    let output = run(&[&sample(), "keeper"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "1:14  keeper\n1:43  keeper\n3:1  keeper\n3 of 44 words\n"
    );
}

#[test]
fn needs_two_arguments() {
    let output = run(&[&sample()]);
    assert_eq!(output.status.code(), Some(2));
}
