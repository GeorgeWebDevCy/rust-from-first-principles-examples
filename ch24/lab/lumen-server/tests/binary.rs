//! The `lumen-serve` program itself: it reports its address, then answers queries.
use std::io::Read;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Command, Stdio};

#[test]
fn the_program_serves_the_files_it_was_given() {
    let mut server = Command::new(env!("CARGO_BIN_EXE_lumen-serve"))
        .args(["data", "library", "--port", "0", "--protocol", "lines"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut messages = BufReader::new(server.stderr.take().unwrap()).lines();
    assert_eq!(
        messages.next().unwrap().unwrap(),
        "lumen-serve: skipped data/latin1.txt: not UTF-8 text"
    );
    let ready = messages.next().unwrap().unwrap();
    let address = ready
        .strip_prefix("lumen-serve: 9 documents, listening on ")
        .unwrap_or_else(|| panic!("unexpected message: {ready}"));

    let mut connection = TcpStream::connect(address).unwrap();
    connection.write_all(b"fog AND harbour\nquit\n").unwrap();
    let reply: Vec<String> = BufReader::new(connection)
        .lines()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        reply,
        [
            "3.00\tlibrary/coast/harbour.txt",
            "2.00\tdata/second.txt",
            ""
        ]
    );
    server.kill().unwrap();
    server.wait().unwrap();
}

#[test]
fn the_program_speaks_http_by_default() {
    let mut server = Command::new(env!("CARGO_BIN_EXE_lumen-serve"))
        .args(["data", "library", "--port", "0"])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut messages = BufReader::new(server.stderr.take().unwrap()).lines();
    messages.next().unwrap().unwrap(); // the skipped file
    let ready = messages.next().unwrap().unwrap();
    let address = ready
        .strip_prefix("lumen-serve: 9 documents, listening on http://")
        .unwrap_or_else(|| panic!("unexpected message: {ready}"));

    // A request written by hand, as in section 24.1.
    let mut connection = TcpStream::connect(address).unwrap();
    connection
        .write_all(
            b"GET /search?q=fog%20AND%20harbour HTTP/1.1\r\n\
              Host: localhost\r\nConnection: close\r\n\r\n",
        )
        .unwrap();
    let mut response = String::new();
    connection.read_to_string(&mut response).unwrap();
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"), "{response}");
    let (_, body) = response.split_once("\r\n\r\n").unwrap();
    let body: serde_json::Value = serde_json::from_str(body).unwrap();
    assert_eq!(body["query"], "fog AND harbour");
    let paths: Vec<&str> = body["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|hit| hit["path"].as_str().unwrap())
        .collect();
    assert_eq!(paths, ["library/coast/harbour.txt", "data/second.txt"]);

    // The request was logged, without its query.
    let logged = messages.next().unwrap().unwrap();
    assert!(
        logged.contains("request method=GET path=\"/search\" status=200"),
        "{logged}"
    );
    server.kill().unwrap();
    server.wait().unwrap();
}

#[test]
fn a_port_in_use_is_reported() {
    let taken = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = taken.local_addr().unwrap().port().to_string();
    let output = Command::new(env!("CARGO_BIN_EXE_lumen-serve"))
        .args(["data/sample.txt", "--port", &port])
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join(".."))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8(output.stderr).unwrap();
    assert!(
        message.starts_with("lumen-serve: the server failed: "),
        "{message}"
    );
}
