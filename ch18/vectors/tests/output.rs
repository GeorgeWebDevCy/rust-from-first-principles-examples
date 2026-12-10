use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch18-vectors"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "size_of::<Vec<u64>>() = 24 bytes
capacity grows: 4 8 16 32 64 128
with_capacity(100): len 100 capacity 100
remove(0) = a, left ['b', 'c', 'd', 'e']
swap_remove(0) = b, left ['e', 'c', 'd']
sorted, deduplicated: [3, 7, 19, 42]
binary_search(19) = Ok(2), binary_search(20) = Err(3)
drained [\"event 1\", \"event 2\"], kept [\"event 3\", \"event 4\", \"event 5\"]
last three pages: [\"results\", \"book\", \"checkout\"]
after push_front and rotate_left: [\"results\", \"book\", \"checkout\", \"start\"]
sorted in place: [\"book\", \"checkout\", \"results\", \"start\"]
";
