use std::process::Command;

#[test]
fn prints_block_and_if_values() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch04-expressions"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "y = 11
17 degrees: bring a jumper
input + 1 = 43
inner level = 30
outer level = 3
"
    );
}
