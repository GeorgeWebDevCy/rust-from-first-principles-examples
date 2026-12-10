//! Scorers: ways of deciding how well a document matches a term.

/// The facts about one term in one document that a scorer may use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TermStats {
    /// How often the term occurs in the document.
    pub count: usize,
    /// How many words the document has.
    pub document_words: usize,
    /// How many documents contain the term.
    pub documents_with_term: usize,
    /// How many documents the index holds.
    pub documents: usize,
}

/// A way of scoring a document for one term. Higher is better.
///
/// In Lab 13 the name was an associated constant. A method does the same job and
/// keeps the trait dyn compatible, so a scorer can be chosen at run time as a
/// `Box<dyn Scorer>`.
pub trait Scorer {
    /// The scorer's name, as used on the command line.
    fn name(&self) -> &'static str;

    fn score(&self, stats: TermStats) -> f64;
}

/// The number of times the term occurs: Lumen's ranking until now.
#[derive(Debug, Default, Clone, Copy)]
pub struct Count;

impl Scorer for Count {
    fn name(&self) -> &'static str {
        "count"
    }

    fn score(&self, stats: TermStats) -> f64 {
        stats.count as f64
    }
}

/// Term frequency times inverse document frequency. A term counts for more when it
/// makes up more of the document, and when fewer documents contain it.
#[derive(Debug, Default, Clone, Copy)]
pub struct TfIdf;

impl Scorer for TfIdf {
    fn name(&self) -> &'static str {
        "tfidf"
    }

    fn score(&self, stats: TermStats) -> f64 {
        let tf = stats.count as f64 / stats.document_words.max(1) as f64;
        let idf =
            ((stats.documents as f64 + 1.0) / (stats.documents_with_term as f64 + 1.0)).ln() + 1.0;
        tf * idf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(count: usize, documents_with_term: usize) -> TermStats {
        TermStats {
            count,
            document_words: 10,
            documents_with_term,
            documents: 4,
        }
    }

    #[test]
    fn count_is_the_number_of_occurrences() {
        assert_eq!(Count.score(stats(3, 1)), 3.0);
        assert_eq!(Count.name(), "count");
    }

    #[test]
    fn scorers_work_as_trait_objects() {
        let scorers: [Box<dyn Scorer>; 2] = [Box::new(Count), Box::new(TfIdf)];
        assert_eq!(scorers[0].name(), "count");
        assert_eq!(scorers[1].name(), "tfidf");
        assert_eq!(scorers[0].score(stats(2, 1)), 2.0);
    }

    #[test]
    fn tfidf_favours_rarer_terms_and_denser_documents() {
        assert!(TfIdf.score(stats(1, 1)) > TfIdf.score(stats(1, 4)));
        assert!(TfIdf.score(stats(2, 2)) > TfIdf.score(stats(1, 2)));
        // A term in every document still scores above zero.
        assert!(TfIdf.score(stats(1, 4)) > 0.0);
    }
}
