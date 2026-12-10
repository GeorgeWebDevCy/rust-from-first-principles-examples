use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch15-formatting"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "€19.99 and -€2.50
[    €19.99] [€19.99    ] [  €19.99  ]
(0.3333333333333333, 2.5) (0.33, 2.50) (0, 2)
Credentials { user: \"ada\", password: \"********\" }
password ok? true
Order { id: 7, items: [\"fog lamp\", \"rope\"], total: Money { cents: 1999 } }
Order {
    id: 7,
    items: [
        \"fog lamp\",
        \"rope\",
    ],
    total: Money {
        cents: 1999,
    },
}
";
