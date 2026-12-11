use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch23-machinery"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "a hand-written future:
  polled with 2 left
  polled with 1 left
  polled with 0 left
  ready after 3 polls
lift-off
an async block awaiting it, then an async fn:
  polled with 1 left
  polled with 0 left
  ready after 2 polls
lift-off, 42
a future woken by another thread:
  ready after 2 polls
the delay is over
";
