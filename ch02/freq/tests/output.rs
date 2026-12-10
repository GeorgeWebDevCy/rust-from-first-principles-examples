use std::path::Path;
use std::process::Command;

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sample.txt")
        .to_string_lossy()
        .into_owned()
}

#[test]
fn shows_the_five_most_common_words() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-freq"))
        .arg(sample())
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "44 words, 26 different\n  10  the\n   3  and\n   3  counts\n   3  keeper\n   2  gulls\n"
    );
}

#[test]
fn reports_a_missing_file_and_exits_with_1() {
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-freq"))
        .arg("no-such-file.txt")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    // The operating system's wording differs; the start and the error number don't.
    assert!(
        stderr.starts_with("lumen: cannot read no-such-file.txt: "),
        "{stderr}"
    );
    assert!(stderr.trim_end().ends_with("(os error 2)"), "{stderr}");
}
