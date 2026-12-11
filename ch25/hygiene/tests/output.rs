use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch25-hygiene"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "add_twice!(total) = 102
tide = rising
x + y * 10 = 12
\"harbour\".len() = 7
[3, 1, 2].iter().max() = Some(3)
  line 44: failed: x < y
Tally { passed: 2, failed: 1 }
ch25/hygiene/src/main.rs:51 in ch25_hygiene
built at compile time: 42
";
