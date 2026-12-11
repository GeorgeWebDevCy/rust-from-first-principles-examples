//! A document classifier for Lumen: multinomial naive Bayes over the terms a
//! tokenizer produces, trained on folders of labelled documents, checked by
//! cross-validation, and saved as JSON.
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use lumen_core::walk::text_files;
use lumen_core::{LumenError, Tokenizer};
use serde::{Deserialize, Serialize};

/// A document whose label is known: the name of the folder it's in.
#[derive(Debug, Clone, PartialEq)]
pub struct Example {
    pub label: String,
    pub path: String,
    pub text: String,
}

/// The text files under each subfolder of `folder`, labelled with the
/// subfolder's name, in path order. Files directly in `folder` have no label and
/// are left out.
pub fn labelled(folder: &str) -> Result<Vec<Example>, LumenError> {
    let root = folder.trim_end_matches(['/', '\\']);
    let mut examples = Vec::new();
    for path in text_files(root)? {
        // `text_files` builds paths as `root/...`, with "/" between the parts.
        let inside = &path[root.len() + 1..];
        let Some((label, _)) = inside.split_once('/') else {
            continue;
        };
        let text = fs::read_to_string(&path).map_err(|source| LumenError::Read {
            path: path.clone(),
            source,
        })?;
        examples.push(Example {
            label: label.to_string(),
            path,
            text,
        });
    }
    Ok(examples)
}

/// What the classifier learned about one label.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
struct Class {
    /// How many training documents had this label.
    documents: usize,
    /// How often each term occurred in them.
    terms: BTreeMap<String, u64>,
    /// The sum of `terms`' counts.
    total: u64,
}

/// The version of the saved file's layout.
pub const FORMAT: u32 = 1;

/// A multinomial naive Bayes classifier.
///
/// It treats a document as a bag of terms, each drawn independently from a
/// distribution that depends only on the label. That's "naive": words aren't
/// independent. But it's fast, needs little data, and works well for text.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Classifier {
    format: u32,
    tokenizer: String,
    /// Added to every term count, so a term never seen with a label doesn't make
    /// that label impossible (Laplace smoothing when it's 1).
    alpha: f64,
    classes: BTreeMap<String, Class>,
    /// The number of different terms in all the training documents.
    vocabulary: usize,
}

/// A label and how likely the classifier thinks it is.
#[derive(Debug, Clone, PartialEq)]
pub struct Prediction {
    pub label: String,
    pub probability: f64,
}

/// Words so common in English that they say nothing about a document's subject.
pub const STOP_WORDS: [&str; 32] = [
    "a", "after", "an", "and", "are", "as", "at", "be", "before", "by", "every", "for", "from",
    "in", "into", "is", "it", "its", "of", "on", "or", "so", "that", "the", "their", "they",
    "this", "to", "until", "was", "were", "with",
];

/// The terms of `text`, as the index would see them, without stop words.
fn terms<T: Tokenizer>(tokenizer: &T, text: &str) -> Vec<String> {
    let tokens = tokenizer.tokenize(text);
    tokens
        .iter()
        .map(|token| tokenizer.normalise(token.text).into_owned())
        .filter(|term| !STOP_WORDS.contains(&term.as_str()))
        .collect()
}

impl Classifier {
    /// Counts the terms of each label's examples. `None` if there are none.
    pub fn train<T: Tokenizer>(examples: &[Example], tokenizer: &T, alpha: f64) -> Option<Self> {
        if examples.is_empty() {
            return None;
        }
        let mut classes: BTreeMap<String, Class> = BTreeMap::new();
        let mut vocabulary = BTreeSet::new();
        for example in examples {
            let class = classes.entry(example.label.clone()).or_default();
            class.documents += 1;
            for term in terms(tokenizer, &example.text) {
                class.total += 1;
                vocabulary.insert(term.clone());
                *class.terms.entry(term).or_default() += 1;
            }
        }
        Some(Classifier {
            format: FORMAT,
            tokenizer: tokenizer.name().to_string(),
            alpha,
            classes,
            vocabulary: vocabulary.len(),
        })
    }

    /// The labels it knows, alphabetically.
    pub fn labels(&self) -> Vec<&str> {
        self.classes.keys().map(String::as_str).collect()
    }

    /// The name of the tokenizer it was trained with; predict with the same one.
    pub fn tokenizer(&self) -> &str {
        &self.tokenizer
    }

    /// Every label with its probability for `text`, most likely first.
    pub fn predict<T: Tokenizer>(&self, tokenizer: &T, text: &str) -> Vec<Prediction> {
        let words = terms(tokenizer, text);
        let documents: usize = self.classes.values().map(|class| class.documents).sum();
        let smoothing = self.alpha * self.vocabulary as f64;

        // Log probabilities: multiplying hundreds of small probabilities would
        // underflow to zero, so add their logarithms instead.
        let mut scores = Vec::new();
        for (label, class) in &self.classes {
            let mut score = (class.documents as f64 / documents as f64).ln();
            let denominator = (class.total as f64 + smoothing).ln();
            for word in &words {
                let Some(count) = self.count_anywhere(word, class) else {
                    // A term no training document had says nothing about labels.
                    continue;
                };
                score += (count as f64 + self.alpha).ln() - denominator;
            }
            scores.push((label, score));
        }

        // Back to probabilities that add up to 1. Subtracting the largest score
        // first keeps every exp() between 0 and 1 (the "log-sum-exp" trick).
        let best = scores
            .iter()
            .map(|&(_, score)| score)
            .fold(f64::NEG_INFINITY, f64::max);
        let total: f64 = scores.iter().map(|&(_, s)| (s - best).exp()).sum();
        let mut predictions: Vec<Prediction> = scores
            .into_iter()
            .map(|(label, score)| Prediction {
                label: label.clone(),
                probability: (score - best).exp() / total,
            })
            .collect();
        predictions.sort_by(|a, b| {
            b.probability
                .total_cmp(&a.probability)
                .then_with(|| a.label.cmp(&b.label))
        });
        predictions
    }

    /// The label `text` most likely has.
    pub fn best<T: Tokenizer>(&self, tokenizer: &T, text: &str) -> Prediction {
        self.predict(tokenizer, text).swap_remove(0)
    }

    /// How often `class` saw `word`: 0 if another class saw it, `None` if no
    /// class did.
    fn count_anywhere(&self, word: &str, class: &Class) -> Option<u64> {
        match class.terms.get(word) {
            Some(&count) => Some(count),
            None => self
                .classes
                .values()
                .any(|other| other.terms.contains_key(word))
                .then_some(0),
        }
    }

    /// Writes the classifier to `path` as JSON.
    pub fn save(&self, path: &Path) -> Result<(), LumenError> {
        let save_error = |source| LumenError::Save {
            path: path.display().to_string(),
            source,
        };
        let json = serde_json::to_string_pretty(self).map_err(std::io::Error::other);
        fs::write(path, json.map_err(save_error)?).map_err(save_error)
    }

    /// Reads a classifier saved by [`Classifier::save`].
    pub fn load(path: &Path) -> Result<Self, LumenError> {
        let name = path.display().to_string();
        let text = fs::read_to_string(path).map_err(|source| LumenError::Read {
            path: name.clone(),
            source,
        })?;
        let load_error = |source| LumenError::Load {
            path: name.clone(),
            source,
        };
        let classifier: Classifier = serde_json::from_str(&text).map_err(load_error)?;
        if classifier.format != FORMAT {
            return Err(LumenError::Format {
                path: name,
                found: classifier.format,
                expected: FORMAT,
            });
        }
        Ok(classifier)
    }
}

/// How well a classifier did on documents it wasn't trained on.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluation {
    pub documents: usize,
    pub correct: usize,
    /// How often each (actual label, predicted label) pair happened.
    pub confusion: BTreeMap<(String, String), usize>,
}

impl Evaluation {
    pub fn accuracy(&self) -> f64 {
        self.correct as f64 / self.documents as f64
    }
}

/// Cross-validation: splits the examples into `k` folds, trains on all but one
/// and tests on that one, `k` times, so every example is tested exactly once by a
/// classifier that never saw it. Example `i` goes in fold `i % k`, so folds take
/// examples from every label even when the examples are sorted by label.
pub fn cross_validate<T: Tokenizer>(
    examples: &[Example],
    tokenizer: &T,
    k: usize,
    alpha: f64,
) -> Option<Evaluation> {
    if k < 2 || k > examples.len() {
        return None;
    }
    let mut evaluation = Evaluation {
        documents: 0,
        correct: 0,
        confusion: BTreeMap::new(),
    };
    for fold in 0..k {
        let (test, train): (Vec<_>, Vec<_>) = examples
            .iter()
            .enumerate()
            .partition(|(i, _)| i % k == fold);
        let train: Vec<Example> = train.into_iter().map(|(_, e)| e.clone()).collect();
        let classifier = Classifier::train(&train, tokenizer, alpha)?;
        for (_, example) in test {
            let predicted = classifier.best(tokenizer, &example.text).label;
            evaluation.documents += 1;
            if predicted == example.label {
                evaluation.correct += 1;
            }
            *evaluation
                .confusion
                .entry((example.label.clone(), predicted))
                .or_default() += 1;
        }
    }
    Some(evaluation)
}
