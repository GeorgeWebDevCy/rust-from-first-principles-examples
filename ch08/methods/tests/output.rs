use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch08-methods"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "30 x 50 (area 1500)
window holds pane? true
scaled: 60 x 100 (area 6000)
same call, written out: 6000
Rectangle { width: 100, height: 100 }
huge: Rectangle { width: 10000, height: 3 }
";
