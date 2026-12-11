use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch30-clusters"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "k = 1: inertia 18.5
k = 2: inertia 9.0
k = 3: inertia 1.6
k = 4: inertia 1.3
k = 5: inertia 1.1
centroids (east, north):
[[1.94, 8.14],
 [4.72, 1.07],
 [8.52, 7.07]]
points per cluster: [30, 30, 30]
[2.5, 7] belongs to the cluster at [1.94, 8.14]
[8, 8] belongs to the cluster at [8.52, 7.07]
";
