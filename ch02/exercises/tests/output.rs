use std::path::Path;
use std::process::Command;

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sample.txt")
        .to_string_lossy()
        .into_owned()
}

fn stdout(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn exercise_3_min_length() {
    assert_eq!(
        stdout(
            env!("CARGO_BIN_EXE_min_length"),
            &[&sample(), "--min-length", "5"]
        ),
        "23 words, 16 different\n   3  counts\n   3  keeper\n   2  gulls\n   2  ships\n   2  waves\n"
    );
}

#[test]
fn exercise_4_percent() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_percent"), &[&sample()]),
        "44 words, 26 different\n  10   22.7%  the\n   3    6.8%  and\n   3    6.8%  counts\n   3    6.8%  keeper\n   2    4.5%  gulls\n"
    );
}
