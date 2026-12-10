use std::process::Command;

#[test]
fn prints_integer_facts() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-integers"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "255 4000000000 -32768
u8 ranges from 0 to 255
i32 ranges from -2147483648 to 2147483647
0xff 0o10 0b101 65
7 / 2 = 3, -7 / 2 = -3, -7 % 2 = -1
checked:     None
wrapping:    4
saturating:  255
overflowing: (4, true)
"
    );
}
