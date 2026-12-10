use std::path::Path;
use std::process::Command;

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sample.txt")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn counts_the_sample() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-count"))
        .arg(sample())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "44 words\n");
}

#[test]
fn panics_with_usage_when_no_file_is_given() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-count"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(101));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("panicked at"), "{stderr}");
    assert!(stderr.contains("usage: lumen <file>"), "{stderr}");
}
