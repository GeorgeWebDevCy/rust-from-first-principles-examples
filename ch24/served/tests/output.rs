use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch24-served"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = " INFO listening
 INFO request method=GET path=/ status=200 OK
GET / said: \"Hello from axum\\n\"
 INFO request method=POST path=/count status=200 OK
POST /count said: {\"count\":4}
 WARN request failed method=GET path=/missing status=404 Not Found
GET /missing: 404 Not Found
 INFO stopped
";
