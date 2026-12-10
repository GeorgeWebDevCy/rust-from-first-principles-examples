use std::process::Command;

#[test]
fn prints_loop_results() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch04-loops"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "first power of two over 1000: 1024
3... 2... 1... lift-off!
1 2 3 9 6 3 0 \n1 + 3 + 5 + 7 + 9 = 25
7 is at Some((1, 2))
"
    );
}
