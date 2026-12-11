use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch21-boxes"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "size_of::<Box<[u8; 1024]>>() = 8
first byte: 7, through Deref
value: -20
size_of::<Expr>() = 24
unboxed: Number(1.5)
area of size 2: 12.57
area of size 2: 4.00
size_of::<Box<dyn Fn(f64) -> f64>>() = 16
";
