//! Chapter 19 exercises: solutions, checked by the tests at the bottom.
use std::borrow::Cow;
use std::collections::BTreeMap;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

// Exercise 1: shortening text.

/// At most `max` characters of `text`. Longer text is cut to `max - 1` characters
/// and ends with "…", so the result is never longer than `max`. Text that fits is
/// returned as it is, without copying.
pub fn truncate_chars(text: &str, max: usize) -> Cow<'_, str> {
    if max == 0 {
        return Cow::Borrowed("");
    }
    match text.char_indices().nth(max) {
        None => Cow::Borrowed(text),
        Some(_) => {
            let (end, _) = text.char_indices().nth(max - 1).unwrap();
            Cow::Owned(format!("{}…", &text[..end]))
        }
    }
}

// Exercise 2: palindromes.

/// Whether `text` reads the same backwards, ignoring case and anything that isn't a
/// letter or digit.
pub fn is_palindrome(text: &str) -> bool {
    let letters: Vec<char> = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();
    letters.iter().eq(letters.iter().rev())
}

// Exercise 3: title case.

/// Each word with its first letter in upper case and the rest in lower case. Words
/// are separated by single spaces in the result.
pub fn title_case(text: &str) -> String {
    let mut words = Vec::new();
    for word in text.split_whitespace() {
        let mut chars = word.chars();
        let mut titled = String::with_capacity(word.len());
        if let Some(first) = chars.next() {
            titled.extend(first.to_uppercase());
            titled.push_str(&chars.as_str().to_lowercase());
        }
        words.push(titled);
    }
    words.join(" ")
}

// Exercise 4: removing accents.

/// `text` without accents or other combining marks, in composed (NFC) form.
pub fn strip_accents(text: &str) -> String {
    text.nfd()
        .filter(|&c| !is_combining_mark(c))
        .nfc()
        .collect()
}

// Exercise 5: settings files.

/// Settings by section, then by key.
pub type Settings = BTreeMap<String, BTreeMap<String, String>>;

/// Parses lines like `[section]` and `key = value`. Blank lines and lines starting
/// with `#` or `;` are ignored, and keys before the first section belong to the
/// section "". An error names the line, counting from 1.
pub fn parse_settings(text: &str) -> Result<Settings, String> {
    let mut settings = Settings::new();
    let mut section = String::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(name) = line.strip_prefix('[') {
            let Some(name) = name.strip_suffix(']') else {
                return Err(format!("line {}: missing ']'", index + 1));
            };
            section = name.trim().to_string();
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            return Err(format!("line {}: expected key = value", index + 1));
        };
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("line {}: empty key", index + 1));
        }
        settings
            .entry(section.clone())
            .or_default()
            .insert(key.to_string(), value.trim().to_string());
    }
    Ok(settings)
}

// Exercise 6: wrapping text.

/// Splits `text` into lines of at most `width` characters, breaking between words.
/// A word longer than `width` gets a line of its own.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    let mut line_chars = 0;
    for word in text.split_whitespace() {
        let word_chars = word.chars().count();
        if line_chars > 0 && line_chars + 1 + word_chars > width {
            lines.push(std::mem::take(&mut line));
            line_chars = 0;
        }
        if line_chars > 0 {
            line.push(' ');
            line_chars += 1;
        }
        line.push_str(word);
        line_chars += word_chars;
    }
    if line_chars > 0 {
        lines.push(line);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_by_characters() {
        assert_eq!(truncate_chars("harbour", 10), "harbour");
        assert!(matches!(truncate_chars("harbour", 7), Cow::Borrowed(_)));
        assert_eq!(truncate_chars("harbour", 5), "harb…");
        assert_eq!(truncate_chars("crème brûlée", 6), "crème…");
        assert_eq!(truncate_chars("fog", 0), "");
        assert_eq!(truncate_chars("fog", 1), "…");
    }

    #[test]
    fn finds_palindromes() {
        assert!(is_palindrome("A man, a plan, a canal: Panama!"));
        assert!(is_palindrome("Was it a car or a cat I saw?"));
        assert!(!is_palindrome("harbour"));
        assert!(is_palindrome(""));
        // The accents break the symmetry, until they're removed (exercise 4).
        let greek = "Νίψον ανομήματα μη μόναν όψιν";
        assert!(!is_palindrome(greek));
        assert!(is_palindrome(&strip_accents(greek)));
    }

    #[test]
    fn title_cases_words() {
        assert_eq!(title_case("the FOG  lifts"), "The Fog Lifts");
        assert_eq!(title_case("ήλιος και ΘΆΛΑΣΣΑ"), "Ήλιος Και Θάλασσα");
        assert_eq!(title_case(""), "");
    }

    #[test]
    fn strips_accents() {
        assert_eq!(strip_accents("Crème brûlée"), "Creme brulee");
        assert_eq!(strip_accents("cafe\u{301}"), "cafe");
        assert_eq!(strip_accents("Ὀδυσσεύς"), "Οδυσσευς");
    }

    #[test]
    fn parses_settings() {
        let text = "# display\nwidth = 80\n[colours]\nsea = blue\n; note\n[ sky ]\nsun=gold\n";
        let settings = parse_settings(text).unwrap();
        assert_eq!(settings[""]["width"], "80");
        assert_eq!(settings["colours"]["sea"], "blue");
        assert_eq!(settings["sky"]["sun"], "gold");
        assert_eq!(
            parse_settings("[open\n"),
            Err(String::from("line 1: missing ']'"))
        );
        assert_eq!(
            parse_settings("a = 1\nb\n"),
            Err(String::from("line 2: expected key = value"))
        );
        assert_eq!(
            parse_settings(" = 1"),
            Err(String::from("line 1: empty key"))
        );
    }

    #[test]
    fn wraps_text() {
        let text = "The fog lifts from the harbour and the ships go out.";
        let lines = wrap(text, 16);
        assert_eq!(
            lines,
            [
                "The fog lifts",
                "from the harbour",
                "and the ships go",
                "out."
            ]
        );
        for line in &lines {
            assert!(line.chars().count() <= 16);
        }
        assert_eq!(wrap("lighthouse keeper", 5), ["lighthouse", "keeper"]);
        assert_eq!(wrap("καλημέρα κόσμε", 8), ["καλημέρα", "κόσμε"]);
        assert!(wrap("   ", 10).is_empty());
    }
}
