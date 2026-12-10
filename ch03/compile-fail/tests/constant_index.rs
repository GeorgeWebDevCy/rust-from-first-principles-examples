//! An out-of-bounds constant index is caught by `cargo build`, but not by `cargo check`.
use std::path::Path;
use std::process::{Command, Output};

fn cargo(subcommand: &str) -> Output {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).join("../build-fail/Cargo.toml");
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join("build-fail");
    Command::new(env!("CARGO"))
        .args([subcommand, "--quiet", "--manifest-path"])
        .arg(manifest)
        .arg("--target-dir")
        .arg(target)
        .output()
        .expect("cargo should run")
}

#[test]
fn check_accepts_it() {
    assert!(cargo("check").status.success());
}

#[test]
fn build_rejects_it_with_the_error_in_the_book() {
    let output = cargo("build");
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("error: this operation will panic at runtime"),
        "{stderr}"
    );
    assert!(
        stderr.contains("index out of bounds: the length is 5 but the index is 7"),
        "{stderr}"
    );
    assert!(
        stderr.contains("`#[deny(unconditional_panic)]` on by default"),
        "{stderr}"
    );
}
