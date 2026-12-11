use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch20-process"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "status: true
stdout: \"Hello, Ada!\\n\"
exit code: Some(3)
stderr: \"something went wrong\\n\"
piped: FOG OVER THE HARBOUR
";
