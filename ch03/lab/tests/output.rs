use std::process::{Command, Output};

fn inspect(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_inspect"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn shows_300() {
    let output = inspect(&["300"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "300 as each integer type (bytes in little-endian order):
  i8   does not fit
  u8   does not fit
  i16  2c 01
  u16  2c 01
  i32  2c 01 00 00
  u32  2c 01 00 00
  i64  2c 01 00 00 00 00 00 00
  u64  2c 01 00 00 00 00 00 00
300 as f64:
  sign 0, exponent 10000000111, fraction 0010110000000000000000000000000000000000000000000000
"
    );
}

#[test]
fn shows_minus_one() {
    let output = inspect(&["-1"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "-1 as each integer type (bytes in little-endian order):
  i8   ff
  u8   does not fit
  i16  ff ff
  u16  does not fit
  i32  ff ff ff ff
  u32  does not fit
  i64  ff ff ff ff ff ff ff ff
  u64  does not fit
-1 as f64:
  sign 1, exponent 01111111111, fraction 0000000000000000000000000000000000000000000000000000
"
    );
}

#[test]
fn rejects_a_fraction() {
    let output = inspect(&["3.5"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "inspect: \"3.5\" is not a whole number: invalid digit found in string\n"
    );
}

#[test]
fn needs_an_argument() {
    let output = inspect(&[]);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(output.stderr).unwrap(),
        "usage: inspect <whole number>\n"
    );
}
