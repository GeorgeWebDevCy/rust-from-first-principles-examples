use std::process::Command;

fn stdout(program: &str) -> String {
    let output = Command::new(program).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn exercise_2_fixes() {
    assert_eq!(stdout(env!("CARGO_BIN_EXE_ex02a")), "Lumen\n== Lumen ==\n");
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_ex02b")),
        "5 words in \"the keeper counts the ships\"\n"
    );
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_ex02c")),
        "hello Ada\nhello Grace\n2 names\n"
    );
}

#[test]
fn exercise_3_drop_order() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_drop_quiz")),
        "pass_through has second
drop first
end of main
drop third
drop fourth
drop second
"
    );
}
