use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch30-tensors"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "shape [2, 2]
a * b, value by value: [0.0, 2.0, 3.0, 0.0]
a.matmul(b): [2.0, 1.0, 4.0, 3.0]
a + 10: [11.0, 12.0, 13.0, 14.0]
sum of each column: [4.0, 6.0]
as one row: [1.0, 2.0, 3.0, 4.0]
exp: [2.718, 7.389, 20.086, 54.598]
y = [8.25]
dy/dx = [5.0, -4.0, 1.0]
step  0: w = 0.0000, slope -6.0000
step  5: w = 2.0170, slope -1.9661
step 10: w = 2.6779, slope -0.6442
step 15: w = 2.8944, slope -0.2111
step 20: w = 2.9654, slope -0.0692
";
