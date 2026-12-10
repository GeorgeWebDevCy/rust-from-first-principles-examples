use std::process::Command;

#[test]
fn runs_without_an_argument() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch10-panics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "retries: 3\naverage: 5\nscore 1: 20\ndone\n"
    );
}

#[test]
fn panics_on_a_bad_index() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch10-panics"))
        .arg("7")
        .env_remove("RUST_BACKTRACE")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(101));
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "retries: 3\naverage: 5\n"
    );
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("panicked at"));
    assert!(stderr.contains("index out of bounds: the len is 3 but the index is 7"));
}
