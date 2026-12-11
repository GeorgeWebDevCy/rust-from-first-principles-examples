use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch24-http"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "--- GET /
HTTP/1.1 200 OK
Content-Type: text/plain
Content-Length: 33
Connection: close

Hello from a hand-written server
--- GET /headers
HTTP/1.1 200 OK
Content-Type: text/plain
Content-Length: 19
Connection: close

You sent 3 headers
--- GET /missing
HTTP/1.1 404 Not Found
Content-Type: text/plain
Content-Length: 13
Connection: close

Nothing here
";
