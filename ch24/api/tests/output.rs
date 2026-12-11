use std::process::Command;

#[test]
fn prints_the_book_output() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch24-api"))
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8(output.stdout).unwrap(), EXPECTED);
}

const EXPECTED: &str = "POST /books -> 201 Created
  0
POST /books -> 201 Created
  1
GET /books -> 200 OK
  [{\"title\":\"The Lighthouse\",\"year\":2025},{\"title\":\"Harbour Lights\",\"year\":2026}]
GET /books?title=LIGHTHOUSE -> 200 OK
  [{\"title\":\"The Lighthouse\",\"year\":2025}]
GET /books/1 -> 200 OK
  {\"title\":\"Harbour Lights\",\"year\":2026}
GET /books/9 -> 404 Not Found
  {\"error\":\"no book with id 9\"}
GET /books/nine -> 400 Bad Request
  Invalid URL: Cannot parse `nine` to a `u64`
POST /books -> 422 Unprocessable Entity
  Failed to deserialize the JSON body into the target type: missing field `year` at line 1 column 20
POST /books -> 400 Bad Request
  Failed to parse the request body as JSON: expected ident at line 1 column 2
DELETE /books -> 405 Method Not Allowed
GET /nowhere -> 404 Not Found
";
