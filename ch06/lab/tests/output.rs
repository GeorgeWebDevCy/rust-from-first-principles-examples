use std::path::Path;
use std::process::Command;

fn data(name: &str) -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../ch02")
        .join(name)
        .to_string_lossy()
        .into_owned()
}

#[test]
fn reports_each_file_and_the_combined_counts() {
    let (a, b) = (data("sample.txt"), data("second.txt"));
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-borrowed"))
        .args([&a, &b, "--top", "3"])
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "{a}: 44 words\n{b}: 13 words\ntotal: 57 words, 30 different\n  13  the\n   4  and\n   3  counts\n"
        )
    );
}

#[test]
fn stops_at_the_first_unreadable_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-borrowed"))
        .args([&data("sample.txt"), "missing.txt"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.starts_with("lumen: cannot read missing.txt: "),
        "{stderr}"
    );
}

#[test]
fn needs_at_least_one_file() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-borrowed"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
}
