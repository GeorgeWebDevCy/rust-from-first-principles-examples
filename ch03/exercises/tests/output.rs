use std::process::Command;

fn stdout(program: &str) -> String {
    let output = Command::new(program).output().unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn exercise_2_predictions() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_predictions")),
        "17 / 5 = 3
-17 % 5 = -2
17.0 / 5.0 = 3.4
255u8 as i8 = -1
-1i8 as u8 = 255
2.9 as u8 = 2
-2.9 as i8 = -2
u8::try_from(-1) = Err(TryFromIntError(()))
i16::MAX.checked_mul(2) = None
200u8.saturating_add(100) = 255
200u8.wrapping_add(100) = 44
"
    );
}

/// Tuple layout isn't guaranteed by the language; these are the sizes Rust 1.96 chooses.
#[test]
fn exercise_5_sizes() {
    assert_eq!(
        stdout(env!("CARGO_BIN_EXE_sizes")),
        "(u32, u8, u8)        8
(u8, u16, u8)        4
(u64, u8)            16
[u8; 0]              0
Option<bool>         1
Option<char>         4
Option<Option<bool>> 1
Option<u64>          16
"
    );
}
