//! Runs clippy on the untidy lint demo and checks it reports the lints the book describes.
use std::path::Path;
use std::process::Command;

#[test]
fn clippy_reports_the_lints_shown_in_the_book() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("lint-demo");
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("lint-demo");
    let output = Command::new(env!("CARGO"))
        .args(["clippy", "--quiet", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .arg("--target-dir")
        .arg(&target)
        .output()
        .expect("cargo clippy should run");
    assert!(output.status.success(), "clippy warns but must not fail");
    let report = String::from_utf8_lossy(&output.stderr);
    for lint in [
        "needless_return",
        "needless_bool",
        "bool_comparison",
        "needless_range_loop",
        "useless_vec",
    ] {
        assert!(
            report.contains(&format!("#{lint}")),
            "missing {lint} in:\n{report}"
        );
    }
    assert_eq!(
        report
            .matches("warning: unneeded `return` statement")
            .count(),
        2
    );
}
