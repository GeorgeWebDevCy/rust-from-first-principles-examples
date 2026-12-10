use std::process::{Command, Output};

fn run(arg: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_ch03-overflow"))
        .arg(arg)
        .output()
        .unwrap()
}

#[test]
fn adds_when_the_result_fits() {
    let output = run("245");
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "245 + 10 = 255\n"
    );
}

/// Tests build in the dev profile, where overflow checks are on.
#[test]
fn panics_on_overflow_in_a_debug_build() {
    let output = run("250");
    assert_eq!(output.status.code(), Some(101));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("attempt to add with overflow"), "{stderr}");
}

#[test]
fn rejects_a_number_that_does_not_fit_in_u8() {
    let output = run("300");
    assert_eq!(output.status.code(), Some(101));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("a number from 0 to 255: ParseIntError { kind: PosOverflow }"),
        "{stderr}"
    );
}
