use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch15-operators"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "a + b = Point { x: 1.5, y: 1.0 }
a - b = Point { x: 0.5, y: 3.0 }
-a = Point { x: -1.0, y: -2.0 }
a * 3 = Point { x: 3.0, y: 6.0 }
3 * a = Point { x: 3.0, y: 6.0 }
after three steps: Point { x: 2.0, y: 0.0 }
a + b == b + a? true
#...
....
...@
corner: @
";
