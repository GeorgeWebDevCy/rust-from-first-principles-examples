use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch20-serialisation"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "{
  \"font-size\": 14,
  \"theme\": \"dark\",
  \"daily-goal\": 30,
  \"recent-books\": [
    \"Moby-Dick\"
  ]
}
round trip equal: true
font-size = 14
theme = \"dark\"
daily-goal = 30
recent-books = [\"Moby-Dick\"]
Settings { font_size: 12, theme: Light, daily_goal: None, recent_books: [] }
error: unknown variant `sepia`, expected `light` or `dark` at line 1 column 34
error: invalid type: string \"big\", expected u32 at line 1 column 19
error: missing field `font-size` at line 1 column 17
a[2].b is null: true
";
