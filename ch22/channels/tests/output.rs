use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch22-channels"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[(\"a.txt\", 100), (\"b.txt\", 200), (\"c.txt\", 300)]
[1, 2, 3, 4, 5], producer done
4 words: fog over the harbour
3 words: ships at sea
4 words: a storm rolls in
send with no receiver: Err(SendError { .. })
recv with no sender: Err(RecvError)
";
