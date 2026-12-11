use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch30-classify"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "training on 300 days, 155 of them cancelled

classes    | true       | false     
true       | 35         | 10        
false      | 5          | 50        

accuracy: 0.850
precision: 0.875 (of the days predicted cancelled, how many were)
recall:    0.778 (of the days cancelled, how many were predicted)
F1 score:  0.824
[985, 35]: cancelled true, probability 0.961
[1012, 24]: cancelled false, probability 0.425
[1030, 8]: cancelled false, probability 0.024
";
