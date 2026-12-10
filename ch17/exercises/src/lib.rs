//! Chapter 17 exercises: solutions, checked by the tests at the bottom.
use std::collections::HashMap;

// Exercise 1: small pipelines.

/// The squares of the odd numbers from 1 to `limit`.
pub fn squares_of_odds(limit: u32) -> Vec<u32> {
    (1..=limit).filter(|n| n % 2 == 1).map(|n| n * n).collect()
}

/// The mean, or `None` for an empty slice.
pub fn average(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    Some(values.iter().sum::<f64>() / values.len() as f64)
}

// Exercise 2: the most common words.

/// The `n` most common words, ignoring case, most common first and ties in
/// alphabetical order.
pub fn top_words(text: &str, n: usize) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for word in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
    {
        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
    }
    let mut ranked: Vec<(String, usize)> = counts.into_iter().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    ranked.into_iter().take(n).collect()
}

// Exercise 3: run-length encoding.

/// Each run of a repeated character, with its length: "aaab" is [('a', 3), ('b', 1)].
pub fn run_lengths(text: &str) -> Vec<(char, usize)> {
    let mut runs = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let mut length = 1;
        while chars.next_if_eq(&c).is_some() {
            length += 1;
        }
        runs.push((c, length));
    }
    runs
}

/// The text that `run_lengths` came from.
pub fn expand(runs: &[(char, usize)]) -> String {
    runs.iter()
        .flat_map(|&(c, length)| std::iter::repeat_n(c, length))
        .collect()
}

// Exercise 4: Fibonacci, ending before overflow.

/// 0, 1, 1, 2, 3, 5, ... for as long as the numbers fit in a `u64`.
pub struct Fibonacci {
    current: Option<u64>,
    next: Option<u64>,
}

pub fn fibonacci() -> Fibonacci {
    Fibonacci {
        current: Some(0),
        next: Some(1),
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.current?;
        self.current = self.next;
        self.next = match self.next {
            Some(next) => current.checked_add(next),
            None => None,
        };
        Some(current)
    }
}

/// The sum of the even Fibonacci numbers below `limit`.
pub fn even_fibonacci_sum(limit: u64) -> u64 {
    fibonacci()
        .take_while(|&n| n < limit)
        .filter(|n| n % 2 == 0)
        .sum()
}

// Exercise 5: parsing every line, or reporting the first bad one.

/// Parses lines of the form "name: score". Blank lines are skipped. The error
/// names the first bad line, counting from 1.
pub fn parse_scores(text: &str) -> Result<Vec<(String, u32)>, String> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| !line.trim().is_empty())
        .map(|(i, line)| {
            let (name, score) = line
                .split_once(':')
                .ok_or_else(|| format!("line {}: no ':'", i + 1))?;
            let score = score
                .trim()
                .parse()
                .map_err(|_| format!("line {}: bad score {:?}", i + 1, score.trim()))?;
            Ok((name.trim().to_string(), score))
        })
        .collect()
}

// Exercise 6: an adapter of your own.

/// Yields each item paired with the one after it: a, b, c gives (a, b), (b, c).
pub struct Pairs<I: Iterator> {
    inner: I,
    previous: Option<I::Item>,
}

impl<I> Iterator for Pairs<I>
where
    I: Iterator,
    I::Item: Clone,
{
    type Item = (I::Item, I::Item);

    fn next(&mut self) -> Option<Self::Item> {
        let previous = match self.previous.take() {
            Some(item) => item,
            None => self.inner.next()?,
        };
        let current = self.inner.next()?;
        self.previous = Some(current.clone());
        Some((previous, current))
    }
}

/// An extension trait: adds `.pairs()` to every iterator.
pub trait PairsExt: Iterator + Sized {
    fn pairs(self) -> Pairs<Self> {
        Pairs {
            inner: self,
            previous: None,
        }
    }
}

impl<I: Iterator> PairsExt for I {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_pipelines() {
        assert_eq!(squares_of_odds(7), [1, 9, 25, 49]);
        assert_eq!(average(&[1.0, 2.0, 6.0]), Some(3.0));
        assert_eq!(average(&[]), None);
    }

    #[test]
    fn counts_words() {
        let text = "The fog, the ships. THE fog! Gulls?";
        assert_eq!(
            top_words(text, 3),
            [
                (String::from("the"), 3),
                (String::from("fog"), 2),
                (String::from("gulls"), 1)
            ]
        );
        assert_eq!(top_words("", 3), []);
    }

    #[test]
    fn run_lengths_round_trip() {
        let runs = run_lengths("aaabccdddd");
        assert_eq!(runs, [('a', 3), ('b', 1), ('c', 2), ('d', 4)]);
        assert_eq!(expand(&runs), "aaabccdddd");
        assert_eq!(run_lengths(""), []);
        assert_eq!(expand(&run_lengths("ééé!")), "ééé!");
    }

    #[test]
    fn fibonacci_stops_before_overflow() {
        let start: Vec<u64> = fibonacci().take(8).collect();
        assert_eq!(start, [0, 1, 1, 2, 3, 5, 8, 13]);
        assert_eq!(fibonacci().count(), 94);
        assert_eq!(fibonacci().last(), Some(12_200_160_415_121_876_738));
        assert_eq!(even_fibonacci_sum(4_000_000), 4_613_732);
    }

    #[test]
    fn parses_or_reports_the_first_bad_line() {
        assert_eq!(
            parse_scores("ada: 90\n\n grace : 85 \n"),
            Ok(vec![(String::from("ada"), 90), (String::from("grace"), 85)])
        );
        assert_eq!(
            parse_scores("ada: 90\ngrace 85\nlin: x"),
            Err(String::from("line 2: no ':'"))
        );
        assert_eq!(
            parse_scores("ada: 90\nlin: x"),
            Err(String::from("line 2: bad score \"x\""))
        );
    }

    #[test]
    fn pairs_adapts_any_iterator() {
        let differences: Vec<i32> = [2, 4, 9, 3]
            .into_iter()
            .pairs()
            .map(|(a, b)| b - a)
            .collect();
        assert_eq!(differences, [2, 5, -6]);
        let words: Vec<(&str, &str)> = "fog over harbour".split(' ').pairs().collect();
        assert_eq!(words, [("fog", "over"), ("over", "harbour")]);
        assert_eq!([1].into_iter().pairs().count(), 0);
        assert_eq!(std::iter::empty::<u8>().pairs().count(), 0);
    }
}
