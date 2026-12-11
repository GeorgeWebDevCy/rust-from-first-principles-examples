//! Properties that must hold for any input, checked on generated cases.
use std::collections::HashSet;

use lumen_core::tokens::tokenize;
use lumen_core::{Index, Query};
use proptest::prelude::*;

/// Queries over a five-word vocabulary, nested up to four levels.
fn query() -> impl Strategy<Value = Query> {
    let leaf = "[a-e]".prop_map(Query::Term);
    leaf.prop_recursive(4, 32, 2, |inner| {
        prop_oneof![
            inner.clone().prop_map(|q| Query::Not(Box::new(q))),
            (inner.clone(), inner.clone()).prop_map(|(l, r)| Query::And(Box::new(l), Box::new(r))),
            (inner.clone(), inner).prop_map(|(l, r)| Query::Or(Box::new(l), Box::new(r))),
        ]
    })
}

/// What a query should mean, written as simply as possible.
fn reference(query: &Query, words: &HashSet<String>) -> bool {
    match query {
        Query::Term(word) => words.contains(word),
        Query::Not(inner) => !reference(inner, words),
        Query::And(left, right) => reference(left, words) && reference(right, words),
        Query::Or(left, right) => reference(left, words) || reference(right, words),
    }
}

proptest! {
    #[test]
    fn printing_then_parsing_gives_the_same_query(query in query()) {
        prop_assert_eq!(Query::parse(&query.to_text()), Ok(query));
    }

    #[test]
    fn the_engine_agrees_with_the_reference(
        documents in prop::collection::vec("([a-e] ){0,6}", 1..5),
        query in query(),
    ) {
        let mut index = Index::new();
        for (i, text) in documents.iter().enumerate() {
            index.add(&format!("{i}.txt"), text.clone());
        }
        let matches = query.matches(&index);
        for (i, text) in documents.iter().enumerate() {
            let words: HashSet<String> = text.split_whitespace().map(String::from).collect();
            prop_assert_eq!(matches[i], reference(&query, &words), "document {:?}", text);
        }
    }

    #[test]
    fn tokens_point_back_into_the_text(text in "[a-zé ,.\n]{0,60}") {
        for token in tokenize(&text) {
            prop_assert!(!token.text.is_empty());
            prop_assert!(token.text.chars().all(char::is_alphanumeric));
            let line = text.lines().nth(token.line - 1).unwrap();
            let rest: String = line.chars().skip(token.column - 1).collect();
            prop_assert!(rest.starts_with(token.text), "{:?} at {}:{}", token.text, token.line, token.column);
        }
    }

    #[test]
    fn search_counts_every_occurrence(words in prop::collection::vec("[a-cA-C]", 0..20)) {
        let text = words.join(" ");
        let mut index = Index::new();
        index.add("doc.txt", text);
        for target in ["a", "b", "c"] {
            let expected = words.iter().filter(|w| w.to_lowercase() == target).count();
            let found = index.search(target).first().map_or(0, |(_, n)| *n);
            prop_assert_eq!(found, expected);
        }
    }
}
