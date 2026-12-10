use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch18-maps"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "[(\"and\", 2), (\"fog\", 1), (\"gulls\", 1), (\"ships\", 1), (\"the\", 3)]
fog on lines [1, 3, 4]
sold the last lamp
no flag in stock
stock now: rope Some(1), lamp None
ada 40, grace 30
cell (1, 2) holds Some('X')
in hour order: {6: 11.0, 9: 14.5, 12: 17.25, 15: 16.0, 18: 13.5}
12:00 to 17:00: [(12, 17.25), (15, 16.0)]
first Some((6, 11.0)), last Some((18, 13.5))
cells in order: [Cell { row: 0, column: 0 }, Cell { row: 1, column: 2 }]
";
