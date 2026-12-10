use std::process::Command;

#[test]
fn prints_tuples_arrays_and_slices() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-compound"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "x = 3, y = -2, second = -2
(\"Ada\", 36, 1.5)
5 days, starting Mon; [0, 0, 0, 0]
[\"Tue\", \"Wed\", \"Thu\"] has 3 days
12 247 157
"
    );
}
