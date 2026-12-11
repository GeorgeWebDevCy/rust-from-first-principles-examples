use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch31-sampling"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str =
    "temperature 0.5: harbour 0.721, sea 0.265, fog 0.013, barn 0.000, piano 0.000
temperature 1: harbour 0.567, sea 0.344, fog 0.077, barn 0.010, piano 0.001
temperature 2: harbour 0.429, sea 0.334, fog 0.158, barn 0.058, piano 0.021
1,000 draws (harbour, sea, fog, barn, piano):
         argmax: [1000, 0, 0, 0, 0]
  temperature 1: [576, 339, 76, 9, 0]
        top-k 2: [621, 379, 0, 0, 0]
      top-p 0.9: [621, 379, 0, 0, 0]
";
