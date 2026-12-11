use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch23-files"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "lines: [(\"a.txt\", 2), (\"b.txt\", 1), (\"c.txt\", 3)]
log: \"started\\nfinished\\n\"
primes below 200,000: 17984
";
