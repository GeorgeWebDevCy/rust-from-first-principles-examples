mod common;

use ch12_integration::{Shelf, slugify};

#[test]
fn titles_stay_sorted() {
    let shelf = common::sample_shelf();
    assert_eq!(
        shelf.titles(),
        ["Lighthouse", "Root Access", "The Weight of Borrowed Stars"]
    );
}

#[test]
fn duplicates_are_refused() {
    let mut shelf = common::sample_shelf();
    assert!(!shelf.add("Lighthouse"));
    assert_eq!(shelf.len(), 3);
}

#[test]
fn slugs_for_every_title() {
    let shelf = common::sample_shelf();
    let slugs: Vec<String> = shelf.titles().iter().map(|t| slugify(t)).collect();
    assert_eq!(
        slugs,
        ["lighthouse", "root-access", "the-weight-of-borrowed-stars"]
    );
    assert!(Shelf::new().is_empty());
}
