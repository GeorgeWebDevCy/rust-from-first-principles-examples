use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch22-parallel"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "primes up to 200,000: 17984 one by one, 17984 in parallel
[1, 4, 9, 16, 25, 36, 49, 64]
[(\"and\", 2), (\"fog\", 3), (\"gulls\", 2), (\"over\", 1), (\"ships\", 2)]
100000 even and 100000 odd
[\"anchor\", \"fog\", \"gulls\", \"harbour\", \"ships\"]
";
