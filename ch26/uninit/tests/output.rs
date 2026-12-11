use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch26-uninit"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[\"buoy 1\", \"buoy 2\", \"buoy 3\"]
full: got \"gulls\" back
[\"fog\", \"tide\"]
popped Some(\"tide\"), 1 left
a StackVec<u64, 8> takes 72 bytes
";
