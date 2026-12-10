use std::process::Command;

/// Sizes of pointers, references and String depend on the platform; the book shows 64-bit.
#[cfg(target_pointer_width = "64")]
#[test]
fn prints_sizes_on_a_64_bit_platform() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-layout"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "u8 1, i32 4, i64 8, u128 16
f64 8, bool 1, char 4, () 0
usize 8 on this 64-bit platform
(u8, u32) 8, [u16; 5] 10
&u8 8, &[u8] 16, &str 16
String 24, Vec<u8> 24, Box<u8> 8
Option<u32> 8, Option<&u32> 8
text: 24 bytes on the stack, 10 bytes of text on the heap
"
    );
}
