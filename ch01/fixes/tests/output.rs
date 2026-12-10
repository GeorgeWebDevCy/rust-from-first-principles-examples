use std::process::Command;

fn stdout(program: &str) -> String {
    let output = Command::new(program).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn dangling_fix_prints_the_first_name() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_dangling_fixed")),
        "The first name was Ada\n"
    );
}

#[test]
fn invalidation_fix_adds_bonuses_after_the_loop() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_invalidation_fixed")),
        "[90, 72, 85, 95, 90]\n"
    );
}
