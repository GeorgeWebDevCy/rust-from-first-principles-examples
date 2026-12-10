use std::process::Command;

#[test]
fn prints_char_and_bool_facts() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-chars"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "true false true
é: U+00E9, 2 bytes in UTF-8
€: U+20AC, 3 bytes in UTF-8
a char value is always 4 bytes
'A' as u32 = 65, b'A' = 65, 97u8 as char = a
true 7
héllo: 6 bytes, 5 chars
"
    );
}
