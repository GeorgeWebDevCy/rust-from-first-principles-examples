use std::path::Path;
use std::process::{Command, Output};

fn sample() -> String {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../sample.txt")
        .to_string_lossy()
        .into_owned()
}

fn lumen(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lumen"))
        .args(args)
        .output()
        .unwrap()
}

/// clap prints the program's file name, which ends in .exe on Windows.
fn text(bytes: Vec<u8>) -> String {
    String::from_utf8(bytes)
        .unwrap()
        .replace("lumen.exe", "lumen")
}

#[test]
fn top_option_limits_the_list() {
    let output = lumen(&[&sample(), "--top", "3"]);
    assert!(output.status.success());
    assert_eq!(
        text(output.stdout),
        "44 words, 26 different\n  10  the\n   3  and\n   3  counts\n"
    );
}

#[test]
fn shows_five_words_by_default() {
    let output = lumen(&[&sample()]);
    assert_eq!(text(output.stdout).lines().count(), 6);
}

#[test]
fn help_is_generated_from_the_struct() {
    let output = lumen(&["--help"]);
    assert!(output.status.success());
    assert_eq!(
        text(output.stdout),
        "Count the words in a text file and show the most common ones

Usage: lumen [OPTIONS] <PATH>

Arguments:
  <PATH>  The text file to read

Options:
  -t, --top <TOP>  How many of the most common words to show [default: 5]
  -h, --help       Print help
  -V, --version    Print version
"
    );
}

#[test]
fn version_comes_from_cargo_toml() {
    assert_eq!(text(lumen(&["--version"]).stdout), "lumen 0.1.0\n");
}

#[test]
fn missing_path_is_a_usage_error() {
    let output = lumen(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        text(output.stderr),
        "error: the following required arguments were not provided:
  <PATH>

Usage: lumen <PATH>

For more information, try '--help'.
"
    );
}

#[test]
fn invalid_number_is_rejected() {
    let output = lumen(&[&sample(), "--top", "many"]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        text(output.stderr),
        "error: invalid value 'many' for '--top <TOP>': invalid digit found in string

For more information, try '--help'.
"
    );
}
