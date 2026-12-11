use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch28-allocations"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "1,000 pushes: 9 allocations
with_capacity, then 1,000 pushes: 1
collect from a range: 1
100 words with format!: 200 allocations
100 words with push_str: 8
100 words into a reserved String: 1
100 words with join: 1
longest word, cloned: 1 allocation
longest word, borrowed: 0
lower case, to_lowercase for every word: 100
lower case, Cow: 10
100 lines with lines(): 100 allocations
100 lines into one buffer: 1
";
