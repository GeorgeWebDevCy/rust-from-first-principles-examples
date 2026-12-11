use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch29-arrays"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "shape [4, 3], 12 values, 2 dimensions
day 2, station 3: 5.3
zeros:
[[0, 0, 0],
 [0, 0, 0]]
linspace: [0, 0.25, 0.5, 0.75, 1]
from a Vec:
[[1, 2, 3],
 [4, 5, 6]]
first day: [4.2, 3.9, 5.1]
station 2: [3.9, 4, 3.7, 4.2]
last two days:
[[4.1, 3.7, 4.9],
 [4.6, 4.2, 5.6]]
every other day at station 1: [4.2, 4.1]
transposed shape: [3, 4]
first day in feet: [13.78, 12.80, 16.73]
mean by station: [4.325, 3.950, 5.225]
total by day: [13.2, 13.7, 12.7, 14.4]
difference from each station's mean:
[[-0.125, -0.050, -0.125],
 [0.075, 0.050, 0.075],
 [-0.225, -0.250, -0.325],
 [0.275, 0.250, 0.375]]
highest by station: [4.6, 4.2, 5.6]
a * b, value by value:
[[0, 2],
 [3, 0]]
a.dot(b), the matrix product:
[[2, 1],
 [4, 3]]
a.dot(v): [50, 110]
cosine similarity: 0.8944
";
