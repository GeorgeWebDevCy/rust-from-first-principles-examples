//! Chapter 5 exercise solutions, with their tests.

/// Exercise 4: takes ownership of the text, changes it in place and hands it back.
/// No new heap buffer is needed unless `push` must grow the existing one.
pub fn shout(mut text: String) -> String {
    text.make_ascii_uppercase();
    text.push('!');
    text
}

/// Exercise 5: reverses the order of the words by moving each one, never copying text.
pub fn reverse_words(mut words: Vec<String>) -> Vec<String> {
    let mut reversed = Vec::new();
    while let Some(word) = words.pop() {
        reversed.push(word);
    }
    reversed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_4_shout() {
        let text = String::from("ahoy");
        let text = shout(text);
        let text = shout(text);
        assert_eq!(text, "AHOY!!");
    }

    #[test]
    fn exercise_5_reverse_words() {
        let words = vec![
            String::from("one"),
            String::from("two"),
            String::from("three"),
        ];
        assert_eq!(reverse_words(words), ["three", "two", "one"]);
        assert!(reverse_words(Vec::new()).is_empty());
    }
}
