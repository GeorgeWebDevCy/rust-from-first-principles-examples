use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch17-consumers"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "total 401, passed 4, best Some(95)
range 58..=95, sentence = \"fog over harbour\"
any over 90? true  all over 50? true  first under 60: Some(58)  where: Some(2)
longest Some(\"lantern\"), shortest Some(\"fog\")
4 distinct, {\"fog\": 3, \"harbour\": 7, \"lantern\": 7, \"ships\": 5}, \"fhsl\"
Ok([1, 2, 3]) invalid digit found in string
high [95, 95, 81] low [72, 58] | [\"fog\", \"harbour\", \"ships\", \"lantern\"] [3, 7, 5, 7]
";
