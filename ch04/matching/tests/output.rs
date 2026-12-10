use std::process::Command;

#[test]
fn prints_match_results() {
    let output = Command::new(env!("CARGO_BIN_EXE_ch04-matching"))
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        "200: OK
204: success
301: redirect
404: not found
418: client error
503: server error
99: not a status code
(0, 0): the origin
(3, 0): on the x axis at 3
(0, -2): on the y axis at -2
(4, 4): on the diagonal y = x at 4
(2, -2): on the diagonal y = -x at 2
(1, 5): somewhere else
3 is a single digit
12 has two digits
100 is a power of ten
150 is big
"
    );
}
