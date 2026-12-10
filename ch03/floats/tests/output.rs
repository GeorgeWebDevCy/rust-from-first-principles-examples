use std::process::Command;

#[test]
fn prints_float_facts() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch03-floats"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "0.1 + 0.2 = 0.30000000000000004
exactly 0.3? false
close to 0.3? true
f32: 0.33333334
f64: 0.3333333333333333
1.0 / 0.0 = inf
NaN equals itself? false
is_nan? true
[-1.0, 0.0, 2.5, 7.25]
"
    );
}
