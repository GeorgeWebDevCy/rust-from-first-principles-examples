//! Chapter 2 exercise solutions that are plain functions, with their tests.
use std::collections::HashMap;

/// Exercise 1: lines, as `wc -l` would count them for text ending in a newline.
pub fn count_lines(text: &str) -> usize {
    text.lines().count()
}

/// Exercise 1: characters (Unicode scalar values), not bytes.
pub fn count_chars(text: &str) -> usize {
    text.chars().count()
}

/// Exercise 2: the first of the longest normalised words, or `None` for text with no words.
pub fn longest_word(text: &str) -> Option<String> {
    let mut longest: Option<String> = None;
    for word in text.split_whitespace() {
        let word = normalise(word);
        let current = longest.as_ref().map_or(0, |w| w.chars().count());
        if word.chars().count() > current {
            longest = Some(word);
        }
    }
    longest
}

pub fn normalise(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

pub fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let word = normalise(word);
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

pub fn most_common(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut pairs: Vec<(&str, usize)> = counts
        .iter()
        .map(|(word, count)| (word.as_str(), *count))
        .collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    pairs.truncate(n);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_lines_and_characters() {
        assert_eq!(count_lines("one\ntwo\n"), 2);
        assert_eq!(count_lines("no newline at the end"), 1);
        assert_eq!(count_lines(""), 0);
        assert_eq!(count_chars("héllo"), 5);
        assert_eq!("héllo".len(), 6); // bytes: é takes two in UTF-8
    }

    #[test]
    fn exercise_2_longest_word() {
        assert_eq!(
            longest_word("A lighthouse keeper."),
            Some("lighthouse".to_string())
        );
        assert_eq!(longest_word("cat dog"), Some("cat".to_string())); // first wins a tie
        assert_eq!(longest_word("  ... "), None);
        assert_eq!(longest_word(""), None);
    }

    #[test]
    fn exercise_5_normalise_handles_more_than_ascii() {
        assert_eq!(normalise("Naïve!"), "naïve");
        assert_eq!(normalise("ÉCOLE,"), "école");
        assert_eq!(normalise("«Straße»"), "straße");
        assert_eq!(normalise("x86-64"), "x86-64"); // inner punctuation stays
    }
}
