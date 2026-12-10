//! Lab 6: Lumen after the refactoring. Functions borrow what they only read,
//! take `&mut` for what they change, and nothing is cloned.
use std::collections::HashMap;
use std::fs;
use std::process;

use clap::Parser;

/// Count the words in text files and show the most common ones.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The text files to read
    #[arg(required = true)]
    paths: Vec<String>,

    /// How many of the most common words to show
    #[arg(short, long, default_value_t = 5)]
    top: usize,
}

fn main() {
    let args = Args::parse();
    let mut combined: HashMap<String, usize> = HashMap::new();
    for path in &args.paths {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) => {
                eprintln!("lumen: cannot read {path}: {error}");
                process::exit(1);
            }
        };
        let counts = count_words(&text);
        println!("{path}: {} words", total(&counts));
        merge(&mut combined, counts);
    }
    println!(
        "total: {} words, {} different",
        total(&combined),
        combined.len()
    );
    for (word, count) in most_common(&combined, args.top) {
        println!("{count:>4}  {word}");
    }
}

fn normalise(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        let word = normalise(word);
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

fn total(counts: &HashMap<String, usize>) -> usize {
    counts.values().sum()
}

/// Adds `from` into `into`. `from` is taken by value so its keys can move
/// into `into` instead of being copied; the caller doesn't need it afterwards.
fn merge(into: &mut HashMap<String, usize>, from: HashMap<String, usize>) {
    for (word, count) in from {
        *into.entry(word).or_insert(0) += count;
    }
}

fn most_common(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
    let mut pairs: Vec<(&str, usize)> = Vec::new();
    for (word, count) in counts {
        pairs.push((word, *count));
    }
    pairs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    pairs.truncate(n);
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_adds_counts_and_moves_new_words_in() {
        let mut combined = count_words("the fog");
        merge(&mut combined, count_words("The ships. The fog."));
        assert_eq!(combined["the"], 3);
        assert_eq!(combined["fog"], 2);
        assert_eq!(combined["ships"], 1);
    }

    #[test]
    fn most_common_borrows_from_the_map() {
        let counts = count_words("b a b c b a");
        assert_eq!(most_common(&counts, 2), [("b", 3), ("a", 2)]);
    }
}
