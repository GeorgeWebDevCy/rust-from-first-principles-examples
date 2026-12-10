//! A zero-copy tokenizer: every token borrows its text from the input.

/// One word of the input, with where it starts (both counted from 1).
#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    pub text: &'a str,
    pub line: usize,
    pub column: usize,
}

/// Splits `text` into tokens: runs of letters and digits. Everything else separates
/// tokens. No text is copied; each token is a slice of `text`.
pub fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    for (line_index, line) in text.lines().enumerate() {
        let mut start: Option<usize> = None;
        for (i, c) in line.char_indices() {
            match (c.is_alphanumeric(), start) {
                (true, None) => start = Some(i),
                (false, Some(s)) => {
                    tokens.push(token(line, s, i, line_index));
                    start = None;
                }
                _ => {}
            }
        }
        if let Some(s) = start {
            tokens.push(token(line, s, line.len(), line_index));
        }
    }
    tokens
}

fn token(line: &str, start: usize, end: usize, line_index: usize) -> Token<'_> {
    Token {
        text: &line[start..end],
        line: line_index + 1,
        column: line[..start].chars().count() + 1,
    }
}

/// The tokens that equal `word`, ignoring case. The results are references into
/// `tokens` (lifetime `'t`), and each token still borrows the original text (`'a`).
pub fn find<'t, 'a>(tokens: &'t [Token<'a>], word: &str) -> Vec<&'t Token<'a>> {
    let word = word.to_lowercase();
    let mut found = Vec::new();
    for token in tokens {
        if token.text.to_lowercase() == word {
            found.push(token);
        }
    }
    found
}

/// A way of splitting text into tokens and turning each token into an index term.
pub trait Tokenizer {
    /// Splits `text` into tokens, recording where each one starts.
    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>>;

    /// The term a word is indexed and searched under: by default, its lower-case form.
    fn normalise(&self, word: &str) -> String {
        word.to_lowercase()
    }
}

/// Runs of letters and digits, as Lumen has always split text.
#[derive(Debug, Default, Clone, Copy)]
pub struct Words;

impl Tokenizer for Words {
    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>> {
        tokenize(text)
    }
}

/// Words, with a crude rule for English plurals: a final "s" is dropped from words of
/// five letters or more, unless the letter before it is also an "s". "Ships" and
/// "ship" become the same term, while "this" and "glass" are left alone. Real
/// stemmers know far more English than this.
#[derive(Debug, Default, Clone, Copy)]
pub struct Stemming;

impl Tokenizer for Stemming {
    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>> {
        tokenize(text)
    }

    fn normalise(&self, word: &str) -> String {
        let word = word.to_lowercase();
        match word.strip_suffix('s') {
            Some(stem) if stem.chars().count() >= 4 && !stem.ends_with('s') => stem.to_string(),
            _ => word,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stemming_merges_simple_plurals_only() {
        let cases = [
            ("Ships", "ship"),
            ("harbours", "harbour"),
            ("this", "this"),
            ("glass", "glass"),
            ("fog", "fog"),
        ];
        for (word, term) in cases {
            assert_eq!(Stemming.normalise(word), term);
            assert_eq!(Words.normalise(word), word.to_lowercase());
        }
    }

    fn texts<'a>(tokens: &[Token<'a>]) -> Vec<&'a str> {
        let mut out = Vec::new();
        for token in tokens {
            out.push(token.text);
        }
        out
    }

    #[test]
    fn splits_on_anything_that_is_not_a_letter_or_digit() {
        let tokens = tokenize("The ships, the waves -- and x86-64!");
        assert_eq!(
            texts(&tokens),
            ["The", "ships", "the", "waves", "and", "x86", "64"]
        );
    }

    #[test]
    fn records_lines_and_columns_in_characters() {
        let tokens = tokenize("fog\n  héllo wörld");
        assert_eq!(
            tokens[2],
            Token {
                text: "wörld",
                line: 2,
                column: 9
            }
        );
    }

    #[test]
    fn tokens_point_into_the_input() {
        let text = String::from("lighthouse keeper");
        let tokens = tokenize(&text);
        let start = text.as_ptr() as usize;
        assert_eq!(tokens[1].text.as_ptr() as usize, start + 11);
    }

    #[test]
    fn empty_and_punctuation_only_input() {
        assert!(tokenize("").is_empty());
        assert!(tokenize(" -- !! \n ... ").is_empty());
    }

    #[test]
    fn finds_ignoring_case() {
        let tokens = tokenize("The keeper. THE ships. the end.");
        assert_eq!(find(&tokens, "the").len(), 3);
        assert!(find(&tokens, "whale").is_empty());
    }
}
