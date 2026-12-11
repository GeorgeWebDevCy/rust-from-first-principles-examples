//! Queries against the sample texts in the workspace's `data` folder.
use lumen_core::{DocId, LumenError, ParseError, Query, index_files};

fn data(names: &[&str]) -> Vec<String> {
    names
        .iter()
        .map(|name| format!("{}/../data/{name}", env!("CARGO_MANIFEST_DIR")))
        .collect()
}

fn run(query: &str) -> Vec<DocId> {
    let index = index_files(&data(&["sample.txt", "second.txt", "storm.txt"])).unwrap();
    Query::parse(query).unwrap().run(&index)
}

#[test]
fn single_words() {
    assert_eq!(run("keeper"), [DocId(0), DocId(2)]);
    assert_eq!(run("whale"), []);
}

#[test]
fn and_or_not() {
    assert_eq!(run("fog NOT keeper"), [DocId(1)]);
    assert_eq!(run("gulls OR harbour"), [DocId(0), DocId(1), DocId(2)]);
    assert_eq!(run("(gulls OR harbour) NOT storm"), [DocId(0), DocId(1)]);
    assert_eq!(run("NOT ships"), []);
}

#[test]
fn operators_must_be_capitals() {
    // "not" in lower case is an ordinary word, and no sample contains it.
    assert_eq!(run("fog not keeper"), []);
}

#[test]
fn every_parse_error() {
    let cases = [
        ("", ParseError::Empty),
        ("fog AND", ParseError::UnexpectedEnd),
        ("(fog", ParseError::UnclosedParen),
        ("fog )", ParseError::Unexpected(String::from(")"))),
        ("AND fog", ParseError::Unexpected(String::from("AND"))),
    ];
    for (text, expected) in cases {
        assert_eq!(Query::parse(text), Err(expected), "{text:?}");
    }
}

#[test]
fn file_errors() {
    assert!(matches!(
        index_files(&data(&["blank.txt"])),
        Err(LumenError::NoDocuments)
    ));
    let error = index_files(&data(&["latin1.txt"])).unwrap_err();
    assert!(matches!(error, LumenError::Read { .. }));
    assert_eq!(error.exit_code(), 1);
}
