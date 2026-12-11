//! A zero-copy tokenizer: every token borrows its text from the input.
use std::borrow::Cow;
use std::str::CharIndices;

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};

/// One word of the input, with where it starts (both counted from 1).
#[derive(Debug, PartialEq)]
pub struct Token<'a> {
    pub text: &'a str,
    pub line: usize,
    pub column: usize,
}

/// Splits `text` into tokens: runs of letters and digits, with any combining marks
/// that follow them. Everything else separates tokens. No text is copied; each
/// token is a slice of `text`.
pub fn tokenize(text: &str) -> Vec<Token<'_>> {
    tokens(text).collect()
}

/// The tokens of `text`, produced lazily, one line at a time.
pub fn tokens(text: &str) -> impl Iterator<Item = Token<'_>> {
    text.lines()
        .enumerate()
        .flat_map(|(line_index, line)| LineTokens::new(line, line_index))
}

/// An iterator over the tokens of one line.
struct LineTokens<'a> {
    line: &'a str,
    line_index: usize,
    chars: CharIndices<'a>,
    /// Where the last token started, as a byte offset and as a column, so that each
    /// token's column is counted from there, not from the start of the line.
    last_start: usize,
    last_column: usize,
}

impl<'a> LineTokens<'a> {
    fn new(line: &'a str, line_index: usize) -> LineTokens<'a> {
        LineTokens {
            line,
            line_index,
            chars: line.char_indices(),
            last_start: 0,
            last_column: 1,
        }
    }
}

impl<'a> Iterator for LineTokens<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        // Skip separators: the token starts at the next letter or digit.
        let (start, _) = self.chars.find(|&(_, c)| c.is_alphanumeric())?;
        // It ends at the next separator, which `find` consumes. That's fine,
        // because the next call would skip it anyway. No separator: end of line.
        let end = self
            .chars
            .find(|&(_, c)| !is_word_char(c))
            .map_or(self.line.len(), |(i, _)| i);
        // Counting only the characters since the last token keeps the work in
        // proportion to the length of the line. Counting from the start of the line
        // for every token made long lines quadratic.
        let column = self.last_column + self.line[self.last_start..start].chars().count();
        self.last_start = start;
        self.last_column = column;
        Some(Token {
            text: &self.line[start..end],
            line: self.line_index + 1,
            column,
        })
    }
}

/// Whether `c` continues a word: a letter or digit, or a combining mark, such as the
/// accent in a decomposed "é", which belongs to the letter before it.
fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || is_combining_mark(c)
}

/// The form of a word that Lumen indexes and searches for, so that words that look
/// the same, or differ only in case, match:
///
/// 1. Composed (NFC), so "e" followed by a combining accent becomes "é".
/// 2. Lower case.
/// 3. Folded further where lower case isn't enough: "ß" becomes "ss", as its upper
///    case "SS" does, and the final sigma "ς" becomes "σ".
///
/// ```
/// use lumen_core::tokens::fold;
///
/// assert_eq!(fold("Cafe\u{301}"), "café");
/// assert_eq!(fold("STRASSE"), fold("Straße"));
/// assert_eq!(fold("ΟΔΥΣΣΕΑΣ"), "οδυσσεασ");
/// ```
pub fn fold(word: &str) -> Cow<'_, str> {
    // Most words are ASCII, which is always composed and has neither special case.
    // Those already in lower case, the most common of all, are returned as they are.
    if word.is_ascii() {
        return if word.bytes().any(|byte| byte.is_ascii_uppercase()) {
            Cow::Owned(word.to_ascii_lowercase())
        } else {
            Cow::Borrowed(word)
        };
    }
    // A quick check settles most other words without composing them. "Maybe" and
    // "No" both mean composing is needed.
    let lower = match is_nfc_quick(word.chars()) {
        IsNormalized::Yes => word.to_lowercase(),
        IsNormalized::Maybe | IsNormalized::No => word.nfc().collect::<String>().to_lowercase(),
    };
    Cow::Owned(if lower.contains(['ß', 'ς']) {
        lower.replace('ß', "ss").replace('ς', "σ")
    } else {
        lower
    })
}

/// The tokens that equal `word` once both are folded. The results are references into
/// `tokens` (lifetime `'t`), and each token still borrows the original text (`'a`).
pub fn find<'t, 'a>(tokens: &'t [Token<'a>], word: &str) -> Vec<&'t Token<'a>> {
    let word = fold(word);
    tokens
        .iter()
        .filter(|token| fold(token.text) == word)
        .collect()
}

/// A way of splitting text into tokens and turning each token into an index term.
pub trait Tokenizer {
    /// Splits `text` into tokens, recording where each one starts.
    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>>;

    /// A short name for the tokenizer, saved with an index so that it's searched
    /// with the tokenizer that built it.
    fn name(&self) -> &str {
        "custom"
    }

    /// The term a word is indexed and searched under: by default, its folded form.
    /// `Cow` lets a word that is already a term be returned without a copy.
    fn normalise<'w>(&self, word: &'w str) -> Cow<'w, str> {
        fold(word)
    }
}

/// Runs of letters and digits, as Lumen has always split text.
#[derive(Debug, Default, Clone, Copy)]
pub struct Words;

impl Tokenizer for Words {
    fn name(&self) -> &str {
        "words"
    }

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
    fn name(&self) -> &str {
        "stemming"
    }

    fn tokenize<'a>(&self, text: &'a str) -> Vec<Token<'a>> {
        tokenize(text)
    }

    fn normalise<'w>(&self, word: &'w str) -> Cow<'w, str> {
        match fold(word) {
            // A borrowed word's stem can be borrowed too: it's a shorter slice.
            Cow::Borrowed(word) => Cow::Borrowed(stem(word).unwrap_or(word)),
            Cow::Owned(word) => match stem(&word) {
                Some(stem) => Cow::Owned(stem.to_string()),
                None => Cow::Owned(word),
            },
        }
    }
}

/// The word without its plural "s", if the rule applies.
fn stem(word: &str) -> Option<&str> {
    word.strip_suffix('s')
        .filter(|stem| stem.chars().count() >= 4 && !stem.ends_with('s'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_count_characters_from_the_start_of_the_line() {
        let line = "Café — naïve façade, ΟΔΥΣΣΕΑΣ and fog";
        for token in tokenize(line) {
            let start = line.find(token.text).unwrap();
            assert_eq!(token.column, line[..start].chars().count() + 1, "{token:?}");
        }
        assert_eq!(tokenize("a\n  b")[1].column, 3);
    }

    #[test]
    fn tokens_are_produced_lazily() {
        let text = "Fog over the harbour.\nShips leave.";
        let mut it = tokens(text);
        assert_eq!(
            it.next(),
            Some(Token {
                text: "Fog",
                line: 1,
                column: 1
            })
        );
        let rest: Vec<Token> = it.collect();
        assert_eq!(rest.len(), 5);
        assert_eq!(
            (rest[3].text, rest[3].line, rest[3].column),
            ("Ships", 2, 1)
        );
    }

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
