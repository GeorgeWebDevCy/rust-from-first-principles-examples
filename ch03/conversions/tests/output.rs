use std::process::Command;

#[test]
fn prints_conversion_results() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-conversions"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "300 as u8   = 44
-1 as u32   = 4294967295
3.99 as i32 = 3
-5.0 as u8  = 0
1e10 as i32 = 2147483647
NaN as i32  = 0
200 200
Ok(200)
Err(TryFromIntError(()))
42 Err(ParseIntError { kind: InvalidDigit })
"
    );
}
