//! Chapter 12: unit tests live next to the code they test.

/// Each word in `text`, lower-cased and without surrounding punctuation, with how
/// often it occurs: most frequent first, ties in alphabetical order.
pub fn word_counts(text: &str) -> Vec<(String, usize)> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for word in text.split_whitespace() {
        let word = normalise(word);
        if word.is_empty() {
            continue;
        }
        match counts.iter_mut().find(|(w, _)| *w == word) {
            Some((_, count)) => *count += 1,
            None => counts.push((word, 1)),
        }
    }
    counts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    counts
}

/// The mean of `values`.
///
/// # Panics
///
/// Panics if `values` is empty.
pub fn average(values: &[f64]) -> f64 {
    assert!(!values.is_empty(), "average of an empty slice");
    values.iter().sum::<f64>() / values.len() as f64
}

/// Parses a percentage such as `"42%"` or `"42"`.
pub fn parse_percentage(text: &str) -> Result<u8, String> {
    let digits = text.trim().trim_end_matches('%');
    let value: u8 = digits
        .parse()
        .map_err(|_| format!("{text:?} is not a whole number"))?;
    if value > 100 {
        return Err(format!("{value}% is more than 100%"));
    }
    Ok(value)
}

// Private: tested here, but not part of the crate's interface.
fn normalise(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphanumeric())
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalise_lowercases_and_strips_punctuation() {
        assert_eq!(normalise("Fog,"), "fog");
        assert_eq!(normalise("\"Keeper!\""), "keeper");
        assert_eq!(normalise("--"), "");
    }

    #[test]
    fn counts_ignore_case_and_punctuation() {
        let counts = word_counts("The fog. THE ships, the fog!");
        assert_eq!(
            counts,
            [
                (String::from("the"), 3),
                (String::from("fog"), 2),
                (String::from("ships"), 1),
            ]
        );
    }

    #[test]
    fn ties_are_alphabetical() {
        let counts = word_counts("gulls ships fog");
        let words: Vec<&str> = counts.iter().map(|(w, _)| w.as_str()).collect();
        assert_eq!(words, ["fog", "gulls", "ships"], "counts were {counts:?}");
    }

    #[test]
    fn empty_text_has_no_words() {
        assert!(word_counts("  ... ").is_empty());
    }

    #[test]
    fn average_of_three() {
        let mean = average(&[2.0, 4.0, 9.0]);
        assert!((mean - 5.0).abs() < 1e-12, "mean was {mean}");
    }

    #[test]
    #[should_panic(expected = "empty slice")]
    fn average_of_nothing_panics() {
        average(&[]);
    }

    #[test]
    fn percentages_parse() -> Result<(), String> {
        assert_eq!(parse_percentage("42%")?, 42);
        assert_eq!(parse_percentage(" 100 ")?, 100);
        Ok(())
    }

    #[test]
    fn bad_percentages_are_errors() {
        assert_ne!(parse_percentage("150%"), Ok(150));
        assert_eq!(
            parse_percentage("150%"),
            Err(String::from("150% is more than 100%"))
        );
        assert!(parse_percentage("lots").is_err());
    }

    #[test]
    #[ignore = "slow: counts a long text"]
    fn a_long_text() {
        let text = "fog ships gulls ".repeat(20_000);
        assert_eq!(word_counts(&text)[0], (String::from("fog"), 20_000));
    }
}
