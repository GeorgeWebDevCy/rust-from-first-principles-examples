use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch29-precision"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "0.1 + 0.2 = 0.30000000000000004
0.1 + 0.2 == 0.3? false
0.1 as f32 is really 0.10000000149011611938
16_777_217 as f32: 16777216
f32 epsilon 1.1920929e-7, f64 epsilon 2.220446049250313e-16
0.1 added 10 million times, f32: 1087937
the same in f64: 999999.9998389754
f32 with Kahan summation: 1000000
variance of [4.0, 7.0, 13.0, 16.0]: 30
the same values plus 1e9:
  sum of squares: -170.66666666666666
  two passes:     30
  Welford:        30
close(0.1 + 0.2, 0.3)? true
close(1e-20, 2e-20)? false
2.5 rounds to 3 (half away from zero)
2.5 rounds to 2 (half to even)
sqrt(-1) = NaN; NaN == NaN? false
NaN < 1? false; NaN > 1? false
partial_cmp: None
max(NaN, 1) = 1
sorted with total_cmp: [-1.0, 2.5, 7.0, NaN]
without NaN: [-1.0, 2.5, 7.0]
checked i32 sum: None
i64 sum: 4000000000; mean 2000000000
";
