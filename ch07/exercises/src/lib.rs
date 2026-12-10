//! Chapter 7 exercise solutions, with their tests.

/// Exercise 2: the last word. One reference in, so no annotation is needed.
pub fn last_word(text: &str) -> &str {
    text.split_whitespace().last().unwrap_or("")
}

/// Exercise 2: one of two strings. The result may come from either, so both share `'a`.
pub fn pick<'a>(first: bool, a: &'a str, b: &'a str) -> &'a str {
    if first { a } else { b }
}

/// Exercise 3: where a word appears in a text, borrowing the text.
#[derive(Debug, PartialEq)]
pub struct Highlight<'a> {
    pub text: &'a str,
    pub start: usize,
    pub end: usize,
}

impl<'a> Highlight<'a> {
    /// The highlighted part. It borrows from the original text, not from `self`,
    /// so it can outlive the `Highlight`.
    pub fn excerpt(&self) -> &'a str {
        &self.text[self.start..self.end]
    }
}

/// Exercise 3: the first place `word` appears in `text`.
pub fn highlight<'a>(text: &'a str, word: &str) -> Option<Highlight<'a>> {
    text.find(word).map(|start| Highlight {
        text,
        start,
        end: start + word.len(),
    })
}

/// Exercise 4: splits "key = value" around the first separator, trimming both sides.
pub fn split_pair(line: &str, separator: char) -> Option<(&str, &str)> {
    line.find(separator)
        .map(|i| (line[..i].trim(), line[i + separator.len_utf8()..].trim()))
}

/// Exercise 5: settings that borrow from the text they were parsed from.
pub fn parse_settings(text: &str) -> Vec<(&str, &str)> {
    let mut settings = Vec::new();
    for line in text.lines() {
        if let Some(pair) = split_pair(line, '=') {
            settings.push(pair);
        }
    }
    settings
}

/// Exercise 5: settings that own their text, so they can outlive it.
pub fn parse_settings_owned(text: &str) -> Vec<(String, String)> {
    let mut settings = Vec::new();
    for (key, value) in parse_settings(text) {
        settings.push((key.to_string(), value.to_string()));
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_2() {
        assert_eq!(last_word("the fog comes in"), "in");
        assert_eq!(last_word("   "), "");
        assert_eq!(pick(true, "fog", "ships"), "fog");
        assert_eq!(pick(false, "fog", "ships"), "ships");
    }

    #[test]
    fn exercise_3_excerpt_outlives_the_highlight() {
        let text = String::from("The keeper counts the ships.");
        let excerpt = match highlight(&text, "counts") {
            Some(h) => h.excerpt(),
            None => "",
        };
        assert_eq!(excerpt, "counts");
        assert_eq!(highlight(&text, "whale"), None);
    }

    #[test]
    fn exercise_4_split_pair() {
        assert_eq!(split_pair("top = 5", '='), Some(("top", "5")));
        assert_eq!(split_pair("a=b=c", '='), Some(("a", "b=c")));
        assert_eq!(split_pair("name → Lumen", '→'), Some(("name", "Lumen")));
        assert_eq!(split_pair("no separator", '='), None);
    }

    #[test]
    fn exercise_5_borrowed_and_owned() {
        let text = String::from("top = 5\n# comment\ncolour = auto");
        assert_eq!(parse_settings(&text), [("top", "5"), ("colour", "auto")]);
        let owned = parse_settings_owned(&text);
        drop(text);
        assert_eq!(owned[1].1, "auto");
    }
}
