//! Lab 2: Lumen reads several files, reports each one and combines the counts.
use std::collections::HashMap;
use std::fs;
use std::io;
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
        match count_file(path) {
            Ok(counts) => {
                let words: usize = counts.values().sum();
                println!("{path}: {words} words");
                for (word, count) in counts {
                    *combined.entry(word).or_insert(0) += count;
                }
            }
            Err(error) => {
                eprintln!("lumen: cannot read {path}: {error}");
                process::exit(1);
            }
        }
    }
    let total: usize = combined.values().sum();
    println!("total: {total} words, {} different", combined.len());
    for (word, count) in most_common(&combined, args.top) {
        println!("{count:>4}  {word}");
    }
}

fn count_file(path: &str) -> Result<HashMap<String, usize>, io::Error> {
    let text = fs::read_to_string(path)?;
    Ok(count_words(&text))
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

fn most_common(counts: &HashMap<String, usize>, n: usize) -> Vec<(&str, usize)> {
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
    fn counts_from_two_texts_combine() {
        let mut combined = count_words("the fog");
        for (word, count) in count_words("The ships. The fog.") {
            *combined.entry(word).or_insert(0) += count;
        }
        assert_eq!(combined["the"], 3);
        assert_eq!(combined["fog"], 2);
        assert_eq!(combined["ships"], 1);
    }
}
