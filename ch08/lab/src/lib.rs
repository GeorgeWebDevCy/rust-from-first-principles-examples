//! Lab 8: Lumen's documents and index.
use std::collections::HashMap;

use lumen_tokens::tokenize;

/// Identifies a document within one index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct DocId(pub usize);

/// A document owned by the index.
#[derive(Debug)]
pub struct Document {
    id: DocId,
    path: String,
    text: String,
    words: usize,
}

impl Document {
    pub fn id(&self) -> DocId {
        self.id
    }

    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn word_count(&self) -> usize {
        self.words
    }

    /// The first non-blank line, trimmed: a reasonable title for a plain-text file.
    pub fn title(&self) -> &str {
        for line in self.text.lines() {
            let line = line.trim();
            if !line.is_empty() {
                return line;
            }
        }
        ""
    }
}

/// One entry in the index: a document containing a term, and how often.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Posting {
    pub document: DocId,
    pub count: usize,
}

/// An inverted index: for each lower-case term, the documents that contain it.
#[derive(Debug, Default)]
pub struct Index {
    documents: Vec<Document>,
    postings: HashMap<String, Vec<Posting>>,
}

impl Index {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a document, taking ownership of its text, and returns its id.
    pub fn add(&mut self, path: &str, text: String) -> DocId {
        let id = DocId(self.documents.len());
        let tokens = tokenize(&text);
        let mut counts: HashMap<String, usize> = HashMap::new();
        for token in &tokens {
            *counts.entry(token.text.to_lowercase()).or_insert(0) += 1;
        }
        let words = tokens.len();
        for (term, count) in counts {
            self.postings.entry(term).or_default().push(Posting {
                document: id,
                count,
            });
        }
        self.documents.push(Document {
            id,
            path: path.to_string(),
            text,
            words,
        });
        id
    }

    pub fn len(&self) -> usize {
        self.documents.len()
    }

    pub fn is_empty(&self) -> bool {
        self.documents.is_empty()
    }

    /// How many different terms the index knows.
    pub fn term_count(&self) -> usize {
        self.postings.len()
    }

    pub fn document(&self, id: DocId) -> Option<&Document> {
        self.documents.get(id.0)
    }

    /// The documents containing `word` (ignoring case), most occurrences first.
    pub fn search(&self, word: &str) -> Vec<(&Document, usize)> {
        let mut results = Vec::new();
        if let Some(postings) = self.postings.get(&word.to_lowercase()) {
            for posting in postings {
                results.push((&self.documents[posting.document.0], posting.count));
            }
        }
        results.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.path.cmp(&b.0.path)));
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Index {
        let mut index = Index::new();
        index.add("a.txt", String::from("The fog.\nThe fog lifts."));
        index.add("b.txt", String::from("\n  Ships in the fog\n"));
        index
    }

    #[test]
    fn documents_get_consecutive_ids_and_titles() {
        let index = sample();
        assert_eq!(index.len(), 2);
        let b = index.document(DocId(1)).unwrap();
        assert_eq!(
            (b.id(), b.path(), b.title()),
            (DocId(1), "b.txt", "Ships in the fog")
        );
        assert_eq!(b.word_count(), 4);
        assert!(index.document(DocId(2)).is_none());
    }

    #[test]
    fn search_ranks_by_count_and_ignores_case() {
        let index = sample();
        let results = index.search("FOG");
        assert_eq!(results.len(), 2);
        assert_eq!((results[0].0.path(), results[0].1), ("a.txt", 2));
        assert_eq!((results[1].0.path(), results[1].1), ("b.txt", 1));
        assert!(index.search("whale").is_empty());
    }

    #[test]
    fn terms_are_counted_once() {
        assert_eq!(sample().term_count(), 5);
        assert!(Index::new().is_empty());
    }
}
