use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch13-generics"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "Some(9)
Some(\"ships\")
Some(2.5)
None
Pair { first: \"right\", second: \"left\" }
larger of 3 and 8: 8
mean: 3.5
in order: \"anchor\", \"fog\", \"lumen\", \"ships\"
contains \"ships\"? true
Ok(42)
0 strings
show::<i32>(7)
show::<&str>(\"seven\")
show::<alloc::vec::Vec<u8>>([7])
Pair<u8> is 2 bytes, Pair<u64> is 16
";
