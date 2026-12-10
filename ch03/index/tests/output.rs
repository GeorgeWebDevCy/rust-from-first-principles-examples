use std::process::{Command, Output};

fn run(arg: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ch03-index"))
        .arg(arg)
        .output()
        .unwrap()
}

#[test]
fn indexes_within_bounds() {
    let output = run("2");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "get(2) = Some(\"Wed\")\ndays[2] = Wed\n"
    );
}

#[test]
fn get_returns_none_and_indexing_panics_out_of_bounds() {
    let output = run("7");
    assert_eq!(output.status.code(), Some(101));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "get(7) = None\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("index out of bounds: the len is 5 but the index is 7"),
        "{stderr}"
    );
}
