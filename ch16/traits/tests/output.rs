use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch16-traits"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "twice: 21 81
longest word: harbour
run_once: all quiet
apply_all: [16, -8, 4]
run_stages: -1
add_five(1) = 6, counter: 1 2 3
add(2, 5) = 7
max(2, 5) = 5
pow(2, 5) = 32
mod: unknown operation
";
