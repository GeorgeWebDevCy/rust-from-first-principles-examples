use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch28-layout"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Reading: 8 bytes, align 4; depth at 0, flag at 4, level at 5
ReadingC: 12 bytes, align 4; flag at 0, depth at 4, level at 8
u32 4, Option<u32> 8, Option<NonZeroU32> 4
Box<u8> 8, Option<Box<u8>> 8, &str 16, Option<&str> 16
bool 1, Option<bool> 1, char 4, Option<char> 4
String 24, Option<String> 24, Vec<u8> 24, Box<[u8]> 16
Shape: 24 bytes
Event: 1028 bytes, SmallEvent: 16 bytes
1000 particles: 12000 bytes as structs, 9000 bytes as arrays
summing x reads 12000 bytes from the structs, 4000 from the arrays
particles per 64-byte cache line: 5 as structs, 16 xs as arrays
";
