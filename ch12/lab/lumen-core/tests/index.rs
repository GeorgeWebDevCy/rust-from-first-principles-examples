//! The index, tested through the crate's public interface only.
use lumen_core::{DocId, Index};

fn harbour() -> Index {
    let mut index = Index::new();
    index.add("a.txt", String::from("Fog. The fog lifts.\nShips wait."));
    index.add(
        "b.txt",
        String::from("\n\n  Ships in the harbour\nships everywhere"),
    );
    index.add("c.txt", String::from("Gulls"));
    index
}

#[test]
fn ids_are_given_in_order() {
    let index = harbour();
    assert_eq!(index.len(), 3);
    let ids: Vec<DocId> = (0..3).map(DocId).collect();
    for id in ids {
        assert_eq!(index.document(id).map(|d| d.id()), Some(id));
    }
    assert!(index.document(DocId(3)).is_none());
}

#[test]
fn titles_skip_blank_lines() {
    let index = harbour();
    let titles: Vec<&str> = (0..3)
        .map(|i| index.document(DocId(i)).unwrap().title())
        .collect();
    assert_eq!(
        titles,
        ["Fog. The fog lifts.", "Ships in the harbour", "Gulls"]
    );
}

#[test]
fn search_ranks_by_count_then_path() {
    let index = harbour();
    let ranked: Vec<(&str, usize)> = index
        .search("SHIPS")
        .iter()
        .map(|(d, n)| (d.path(), *n))
        .collect();
    assert_eq!(ranked, [("b.txt", 2), ("a.txt", 1)]);
}

#[test]
fn unknown_words_find_nothing() {
    assert!(harbour().search("whale").is_empty());
    assert!(Index::new().search("fog").is_empty());
}

#[test]
fn term_count_counts_each_term_once() {
    // fog the lifts ships wait in harbour everywhere gulls
    assert_eq!(harbour().term_count(), 9);
}
