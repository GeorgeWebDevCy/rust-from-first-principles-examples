use std::process::Command;

fn run(args: &[&str]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_greet"))
        .args(args)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn greets_the_name_given() {
    assert_eq!(run(&["Ada"]), "Hello, Ada!\n");
}

#[test]
fn greets_the_world_without_a_name() {
    assert_eq!(run(&[]), "Hello, world!\n");
}

#[test]
fn ignores_extra_words() {
    assert_eq!(run(&["Grace", "Hopper"]), "Hello, Grace!\n");
}
