//! Exercise 4: show each word's share of all the words.
use std::env;
use std::fs;

use ch02_exercises::{count_words, most_common};

fn main() {
    let path = env::args().nth(1).expect("usage: percent <file>");
    let text = fs::read_to_string(&path).expect("could not read the file");
    let counts = count_words(&text);
    let total: usize = counts.values().sum();
    println!("{total} words, {} different", counts.len());
    for (word, count) in most_common(&counts, 5) {
        let share = count as f64 / total as f64 * 100.0;
        println!("{count:>4}  {share:>5.1}%  {word}");
    }
}
