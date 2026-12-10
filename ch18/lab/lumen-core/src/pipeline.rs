//! Ranking pipelines: stages, written as closures, that filter and re-score a
//! ranked list of documents.
use std::collections::HashSet;

use crate::index::Document;
use crate::topk::{Ranked, top_k};

/// Decides whether a document stays in the results.
pub type Filter<'a> = Box<dyn Fn(&Document) -> bool + 'a>;

/// Computes a document's new score from its current one.
pub type Adjuster<'a> = Box<dyn Fn(&Document, f64) -> f64 + 'a>;

enum Stage<'a> {
    Keep(Filter<'a>),
    Adjust(Adjuster<'a>),
}

/// Stages applied in the order they were added, then an optional limit.
///
/// The stages may borrow data for `'a`, such as the command-line arguments.
///
/// ```
/// use lumen_core::{Index, pipeline::{Pipeline, min_words}};
///
/// let mut index = Index::new();
/// let short = index.add("a.txt", String::from("Fog."));
/// let long = index.add("b.txt", String::from("Fog over the harbour."));
/// let ranked = vec![
///     (index.document(short).unwrap(), 1.0),
///     (index.document(long).unwrap(), 1.0),
/// ];
///
/// let pipeline = Pipeline::new()
///     .keep("min-words", min_words(2))
///     .adjust("double", |_, score| score * 2.0);
/// let results = pipeline.apply(ranked);
/// assert_eq!(results.len(), 1);
/// assert_eq!((results[0].0.path(), results[0].1), ("b.txt", 2.0));
/// ```
#[derive(Default)]
pub struct Pipeline<'a> {
    stages: Vec<(String, Stage<'a>)>,
    limit: Option<usize>,
}

impl<'a> Pipeline<'a> {
    /// A pipeline that changes nothing.
    pub fn new() -> Pipeline<'a> {
        Pipeline::default()
    }

    /// Adds a stage that keeps only the documents `filter` accepts.
    pub fn keep(mut self, name: &str, filter: impl Fn(&Document) -> bool + 'a) -> Pipeline<'a> {
        self.stages
            .push((name.to_string(), Stage::Keep(Box::new(filter))));
        self
    }

    /// Adds a stage that replaces each score with `adjust(document, score)`.
    pub fn adjust(
        mut self,
        name: &str,
        adjust: impl Fn(&Document, f64) -> f64 + 'a,
    ) -> Pipeline<'a> {
        self.stages
            .push((name.to_string(), Stage::Adjust(Box::new(adjust))));
        self
    }

    /// Keeps at most `n` results, after every stage has run.
    pub fn limit(mut self, n: usize) -> Pipeline<'a> {
        self.limit = Some(n);
        self
    }

    /// The stages' names, in order.
    pub fn names(&self) -> Vec<&str> {
        self.stages.iter().map(|(name, _)| name.as_str()).collect()
    }

    /// Runs the stages over `ranked`. If any stage changed the scores, the
    /// results are put in order again, best first, with ties in path order.
    /// With a limit of `k`, only the best `k` are found, with a heap; the rest
    /// are never sorted.
    pub fn apply<'d>(&self, ranked: Vec<(&'d Document, f64)>) -> Vec<(&'d Document, f64)> {
        let mut results = ranked;
        let mut rescored = false;
        for (_, stage) in &self.stages {
            match stage {
                Stage::Keep(filter) => results.retain(|(document, _)| filter(document)),
                Stage::Adjust(adjust) => {
                    for (document, score) in &mut results {
                        *score = adjust(document, *score);
                    }
                    rescored = true;
                }
            }
        }
        match (rescored, self.limit) {
            (true, Some(k)) => top_k(
                results
                    .into_iter()
                    .map(|(document, score)| Ranked { document, score }),
                k,
            )
            .into_iter()
            .map(|ranked| (ranked.document, ranked.score))
            .collect(),
            (true, None) => {
                results.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.path().cmp(b.0.path())));
                results
            }
            (false, Some(k)) => {
                results.truncate(k);
                results
            }
            (false, None) => results,
        }
    }
}

/// Keeps documents of at least `n` words.
pub fn min_words(n: usize) -> impl Fn(&Document) -> bool {
    move |document| document.word_count() >= n
}

/// Keeps documents whose path contains `text`. The closure borrows `text`, so
/// it can't outlive it.
pub fn path_contains(text: &str) -> impl Fn(&Document) -> bool + '_ {
    move |document| document.path().contains(text)
}

/// Multiplies the score of every document whose title contains one of `terms`,
/// ignoring case, by `factor`. It takes the terms by value, so the closure can
/// own them and borrows nothing.
pub fn title_boost(terms: Vec<String>, factor: f64) -> impl Fn(&Document, f64) -> f64 {
    let mut wanted = HashSet::new();
    for term in terms {
        wanted.insert(term.to_lowercase());
    }
    move |document, score| {
        let title = document.title().to_lowercase();
        for word in title.split(|c: char| !c.is_alphanumeric()) {
            // A `HashSet<String>` can be searched with a `&str`: `Borrow` (Chapter 15).
            if wanted.contains(word) {
                return score * factor;
            }
        }
        score
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::index::Index;

    fn index() -> Index {
        let mut index = Index::new();
        index.add(
            "notes/fog.txt",
            String::from("Fog\nThick fog over the harbour."),
        );
        index.add("notes/ships.txt", String::from("Ships\nShips leave."));
        index.add("log/storm.txt", String::from("A storm\nNo ships tonight."));
        index
    }

    fn ranked(index: &Index) -> Vec<(&Document, f64)> {
        let mut ranked = Vec::new();
        for (i, score) in [3.0, 2.0, 1.0].into_iter().enumerate() {
            ranked.push((index.document(crate::DocId(i)).unwrap(), score));
        }
        ranked
    }

    fn paths(results: &[(&Document, f64)]) -> Vec<String> {
        let mut paths = Vec::new();
        for (document, score) in results {
            paths.push(format!("{} {score}", document.path()));
        }
        paths
    }

    #[test]
    fn an_empty_pipeline_changes_nothing() {
        let index = index();
        let pipeline = Pipeline::new();
        assert_eq!(pipeline.apply(ranked(&index)).len(), 3);
        assert!(pipeline.names().is_empty());
    }

    #[test]
    fn filters_keep_the_order() {
        let index = index();
        let folder = String::from("notes/");
        let pipeline = Pipeline::new()
            .keep("in", path_contains(&folder))
            .keep("min-words", min_words(4));
        assert_eq!(pipeline.names(), ["in", "min-words"]);
        assert_eq!(paths(&pipeline.apply(ranked(&index))), ["notes/fog.txt 3"]);
    }

    #[test]
    fn adjusting_resorts_and_limit_cuts() {
        let index = index();
        let pipeline = Pipeline::new()
            .adjust(
                "boost",
                title_boost(vec![String::from("SHIPS"), String::from("storm")], 10.0),
            )
            .limit(2);
        assert_eq!(
            paths(&pipeline.apply(ranked(&index))),
            ["notes/ships.txt 20", "log/storm.txt 10"]
        );
    }

    #[test]
    fn closures_can_capture_state() {
        let index = index();
        let mut seen = 0;
        let penalty = 0.5;
        let pipeline = Pipeline::new().adjust("penalty", move |_, score| score - penalty);
        for (_, score) in pipeline.apply(ranked(&index)) {
            seen += 1;
            assert!(score < 3.0);
        }
        assert_eq!(seen, 3);
    }
}
