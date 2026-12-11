//! Indexing on several threads must give exactly the index one thread gives.
use lumen_core::{Index, LumenError, Words, index_paths};

/// Everything a search can see of an index: each document, and each term's postings.
fn contents(index: &Index) -> Vec<String> {
    let mut lines = Vec::new();
    for i in 0..index.len() {
        let document = index.document(lumen_core::DocId(i)).unwrap();
        lines.push(format!(
            "{} {} {}",
            document.path(),
            document.word_count(),
            document.title()
        ));
    }
    for term in index.vocabulary() {
        let postings: Vec<String> = index
            .search(term)
            .iter()
            .map(|(document, count)| format!("{}:{count}", document.path()))
            .collect();
        lines.push(format!("{term} {}", postings.join(" ")));
    }
    lines
}

fn workspace(path: &str) -> String {
    format!("{}/../{path}", env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn any_number_of_jobs_gives_the_same_index() {
    let paths = [workspace("data"), workspace("library")];
    let one = index_paths(&paths, Words, 1).unwrap();
    for jobs in [2, 3, 16] {
        let many = index_paths(&paths, Words, jobs).unwrap();
        assert_eq!(contents(&many.index), contents(&one.index), "{jobs} jobs");
        assert_eq!(many.skipped, one.skipped);
    }
    assert_eq!(one.index.len(), 9);
    assert_eq!(one.skipped.len(), 1);
}

#[test]
fn the_first_error_is_the_same_whatever_the_jobs() {
    let paths = [
        workspace("data/sample.txt"),
        workspace("data/latin1.txt"),
        workspace("data/missing.txt"),
    ];
    for jobs in [1, 3] {
        let error = index_paths(&paths, Words, jobs).unwrap_err();
        assert!(
            matches!(&error, LumenError::Read { path, .. } if path.ends_with("latin1.txt")),
            "{jobs} jobs: {error}"
        );
    }
}

#[test]
fn add_all_matches_add() {
    let documents: Vec<(String, String)> = (0..50)
        .map(|i| {
            (
                format!("{i}.txt"),
                format!("fog {i} ships {} harbour", i % 7),
            )
        })
        .collect();
    let mut one_by_one = Index::new();
    for (path, text) in documents.clone() {
        one_by_one.add(&path, text);
    }
    let mut all_at_once = Index::new();
    let ids = all_at_once.add_all(documents, 4);
    assert_eq!(ids.len(), 50);
    assert_eq!(contents(&all_at_once), contents(&one_by_one));
}
