use std::process::Command;

fn run(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn exercise_3_two_names() {
    let program = env!("CARGO_BIN_EXE_two_names");
    assert_eq!(run(program, &["Ada", "Lovelace"]), "Hello, Ada Lovelace!\n");
    assert_eq!(run(program, &["Ada"]), "Hello, Ada!\n");
    assert_eq!(run(program, &[]), "Hello, world!\n");
}

#[test]
fn exercise_5_new_vector() {
    assert_eq!(
        run(env!("CARGO_BIN_EXE_new_vector"), &[]),
        "[90, 72, 85, 95, 90]\n"
    );
}

#[test]
fn exercise_6_is_even() {
    assert_eq!(
        run(env!("CARGO_BIN_EXE_is_even"), &[]),
        "-3 is even: false\n0 is even: true\n7 is even: false\n10 is even: true\n"
    );
}
