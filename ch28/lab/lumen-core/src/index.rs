//! Documents and the inverted index.
use std::collections::HashMap;

use rustc_hash::FxBuildHasher;

use lumen_vector::Vector;
use serde::{Deserialize, Serialize};

use crate::parallel::parallel_map;
use crate::score::{Scorer, TermStats};
use crate::tokens::{Token, Tokenizer, Words};

/// Identifies a document within one index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct DocId(pub usize);

/// A document owned by the index.
#[derive(Debug, Serialize, Deserialize)]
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
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
struct Posting {
    document: DocId,
    count: usize,
}

/// The maps of terms use FxHash, a much quicker hash function than the standard
/// library's SipHash. SipHash resists "hash flooding", keys chosen so that they all
/// land in one bucket; FxHash doesn't. Lumen indexes the user's own files, which don't
/// attack it, so it takes the speed.
type TermMap<V> = HashMap<String, V, FxBuildHasher>;

/// A document tokenized and counted by [`Index::analyse`], ready for
/// [`Index::insert`].
#[derive(Debug)]
pub struct Analysed {
    path: String,
    text: String,
    words: usize,
    terms: TermMap<usize>,
}

/// An inverted index: for each term, the documents that contain it. The tokenizer
/// `T` decides what the terms are; by default, lower-case words.
///
/// An index can be saved and loaded with serde (see [`crate::store`]). The tokenizer
/// isn't saved: it's code, not data. Loading creates it with `Default`.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(bound(serialize = "", deserialize = "T: Default"))]
pub struct Index<T = Words> {
    #[serde(skip)]
    tokenizer: T,
    documents: Vec<Document>,
    postings: TermMap<Vec<Posting>>,
}

impl Index {
    /// An empty index that splits text into words, as Lumen always has.
    pub fn new() -> Self {
        Self::default()
    }
}

/// Methods that don't need to know anything about the tokenizer.
impl<T> Index<T> {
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

    /// The tokenizer that splits and normalises this index's text.
    pub fn tokenizer(&self) -> &T {
        &self.tokenizer
    }

    /// The same documents and terms, with `tokenizer` in place of the current one.
    /// For use only with a tokenizer of the kind that built the index.
    pub(crate) fn searched_with(self, tokenizer: T) -> Index<T> {
        Index { tokenizer, ..self }
    }
}

impl<T: Tokenizer> Index<T> {
    /// How often each term occurs among `tokens`, after normalising.
    fn term_counts(&self, tokens: &[Token<'_>]) -> TermMap<usize> {
        let mut counts = TermMap::default();
        for token in tokens {
            let term = self.tokenizer.normalise(token.text);
            // `entry` needs an owned key, so it would allocate for every word. Looking
            // up with a `&str` first allocates only for a term seen for the first time.
            match counts.get_mut(term.as_ref()) {
                Some(count) => *count += 1,
                None => {
                    counts.insert(term.into_owned(), 1);
                }
            }
        }
        counts
    }

    /// The postings for `word`, normalised: an empty slice if it isn't indexed.
    fn postings(&self, word: &str) -> &[Posting] {
        self.postings
            .get(self.tokenizer.normalise(word).as_ref())
            .map_or(&[], Vec::as_slice)
    }

    /// An empty index that uses `tokenizer`.
    pub fn with_tokenizer(tokenizer: T) -> Self {
        Index {
            tokenizer,
            documents: Vec::new(),
            postings: TermMap::default(),
        }
    }

    /// Adds a document, taking ownership of its text, and returns its id.
    pub fn add(&mut self, path: &str, text: String) -> DocId {
        let analysed = self.analyse(path, text);
        self.insert(analysed)
    }

    /// Tokenizes a document and counts its terms, without adding it. This is the slow
    /// part of adding a document, and it needs only shared access to the index, so
    /// many threads can analyse documents at once. [`insert`](Self::insert) adds the
    /// result.
    pub fn analyse(&self, path: &str, text: String) -> Analysed {
        let tokens = self.tokenizer.tokenize(&text);
        let words = tokens.len();
        let terms = self.term_counts(&tokens);
        drop(tokens); // the tokens borrow `text`, which moves below
        Analysed {
            path: path.to_string(),
            text,
            words,
            terms,
        }
    }

    /// Adds documents, given as paths and texts, analysing them on up to `jobs`
    /// threads. Their ids follow the order of `documents`, as if each had been added
    /// with [`add`](Self::add).
    pub fn add_all(&mut self, documents: Vec<(String, String)>, jobs: usize) -> Vec<DocId>
    where
        T: Sync,
    {
        let analysed = parallel_map(documents, jobs, |(path, text)| self.analyse(&path, text));
        analysed
            .into_iter()
            .map(|document| self.insert(document))
            .collect()
    }

    /// Adds a document that [`analyse`](Self::analyse) prepared, and returns its id.
    /// Ids are given out in the order documents are inserted.
    pub fn insert(&mut self, analysed: Analysed) -> DocId {
        let id = DocId(self.documents.len());
        for (term, count) in analysed.terms {
            self.postings.entry(term).or_default().push(Posting {
                document: id,
                count,
            });
        }
        self.documents.push(Document {
            id,
            path: analysed.path,
            text: analysed.text,
            words: analysed.words,
        });
        id
    }

    /// The documents containing `word`, most occurrences first. The word is
    /// normalised by the tokenizer first, so the search ignores case.
    pub fn search(&self, word: &str) -> Vec<(&Document, usize)> {
        let mut results: Vec<(&Document, usize)> = self
            .postings(word)
            .iter()
            .map(|posting| (&self.documents[posting.document.0], posting.count))
            .collect();
        results.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.path.cmp(&b.0.path)));
        results
    }

    /// The documents containing `word`, scored by `scorer`, best first.
    ///
    /// `S: ?Sized` lets `scorer` be a trait object, `&dyn Scorer`, as well as a
    /// reference to a concrete scorer.
    pub fn rank<S: Scorer + ?Sized>(&self, word: &str, scorer: &S) -> Vec<(&Document, f64)> {
        let postings = self.postings(word);
        let mut results: Vec<(&Document, f64)> = postings
            .iter()
            .map(|posting| {
                let document = &self.documents[posting.document.0];
                let stats = TermStats {
                    count: posting.count,
                    document_words: document.words,
                    documents_with_term: postings.len(),
                    documents: self.documents.len(),
                };
                (document, scorer.score(stats))
            })
            .collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.path.cmp(&b.0.path)));
        results
    }

    /// Every term in the index, in alphabetical order. Position `i` of a term
    /// vector counts the `i`th term of this list.
    pub fn vocabulary(&self) -> Vec<&str> {
        let mut terms: Vec<&str> = self.postings.keys().map(String::as_str).collect();
        terms.sort_unstable();
        terms
    }

    /// The indexed terms that start with `prefix`, in alphabetical order, each
    /// with the number of documents that contain it. The prefix is normalised
    /// like a word, so it ignores case.
    ///
    /// ```
    /// use lumen_core::Index;
    ///
    /// let mut index = Index::new();
    /// index.add("a.txt", String::from("The harbour, the harbourmaster."));
    /// index.add("b.txt", String::from("A harbour and a hare."));
    /// assert_eq!(
    ///     index.terms_with_prefix("HARB"),
    ///     [("harbour", 2), ("harbourmaster", 1)]
    /// );
    /// ```
    ///
    /// It sorts the vocabulary, then binary-searches it for the first term not
    /// less than `prefix`: the terms with that prefix follow it in a run.
    pub fn terms_with_prefix(&self, prefix: &str) -> Vec<(&str, usize)> {
        let prefix = self.tokenizer.normalise(prefix);
        let terms = self.vocabulary();
        let start = terms.partition_point(|term| *term < prefix.as_ref());
        terms[start..]
            .iter()
            .take_while(|term| term.starts_with(prefix.as_ref()))
            .map(|&term| (term, self.postings[term].len()))
            .collect()
    }

    /// How often each vocabulary term occurs in `text`, after normalising.
    /// Words the index has never seen have no position, so they're left out.
    pub fn term_vector(&self, text: &str) -> Vector {
        self.term_vector_over(&self.vocabulary(), text)
    }

    /// [`Index::term_vector`], with the vocabulary already sorted.
    fn term_vector_over(&self, vocabulary: &[&str], text: &str) -> Vector {
        let counts = self.term_counts(&self.tokenizer.tokenize(text));
        vocabulary
            .iter()
            .map(|term| counts.get(*term).copied().unwrap_or(0) as f32)
            .collect()
    }

    /// The documents in `ids`, best first, by the cosine similarity of their
    /// term vectors to the term vector of `text`. A document with nothing in
    /// common with `text` scores 0.
    pub fn rank_like(&self, ids: &[DocId], text: &str) -> Vec<(DocId, f32)> {
        // Sort the vocabulary once, not once per document.
        let vocabulary = self.vocabulary();
        let target = self.term_vector_over(&vocabulary, text);
        let mut results: Vec<(DocId, f32)> = ids
            .iter()
            .filter_map(|&id| self.document(id).map(|document| (id, document)))
            .map(|(id, document)| {
                let vector = self.term_vector_over(&vocabulary, document.text());
                (id, vector.cosine_similarity(&target).unwrap_or(0.0))
            })
            .collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::{Count, TfIdf};
    use crate::tokens::Stemming;

    fn sample() -> Index {
        let mut index = Index::new();
        index.add("a.txt", String::from("The fog.\nThe fog lifts."));
        index.add("b.txt", String::from("\n  Ships in the fog\n"));
        index
    }

    #[test]
    fn term_vectors_follow_the_vocabulary() {
        let index = sample();
        assert_eq!(index.vocabulary(), ["fog", "in", "lifts", "ships", "the"]);
        let vector = index.term_vector("The FOG, the fog and the whale");
        assert_eq!(vector, Vector::from([2.0, 0.0, 0.0, 0.0, 3.0]));
    }

    #[test]
    fn rank_like_puts_the_most_similar_first() {
        let index = sample();
        let ranked = index.rank_like(&[DocId(0), DocId(1)], "ships in the harbour");
        assert_eq!(ranked[0].0, DocId(1));
        assert!(ranked[0].1 > ranked[1].1);
        let unrelated = index.rank_like(&[DocId(0)], "whale");
        assert_eq!(unrelated, [(DocId(0), 0.0)]);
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
    fn the_tokenizer_decides_what_the_terms_are() {
        let mut index = Index::with_tokenizer(Stemming);
        index.add("a.txt", String::from("One ship."));
        index.add("b.txt", String::from("Ships, ships and more ships."));
        let found: Vec<(&str, usize)> = index
            .search("SHIP")
            .iter()
            .map(|(document, count)| (document.path(), *count))
            .collect();
        assert_eq!(found, [("b.txt", 3), ("a.txt", 1)]);
        assert_eq!(Index::new().search("ship").len(), 0);
    }

    #[test]
    fn rank_orders_by_the_scorer() {
        let index = sample();
        let by_count = index.rank("fog", &Count);
        assert_eq!((by_count[0].0.path(), by_count[0].1), ("a.txt", 2.0));
        // b.txt has one "fog" in 4 words; a.txt has two in 5. Both contain the term,
        // so tf-idf ranks them by density: 0.4 beats 0.25.
        let by_tfidf = index.rank("fog", &TfIdf);
        assert_eq!(by_tfidf[0].0.path(), "a.txt");
        assert!(index.rank("whale", &TfIdf).is_empty());
    }

    #[test]
    fn terms_are_counted_once() {
        assert_eq!(sample().term_count(), 5);
        assert!(Index::new().is_empty());
    }
}
