use std::env;
use std::fs;

fn main() {
    let path = env::args().nth(1).expect("usage: lumen <file>");
    let text = fs::read_to_string(&path).expect("could not read the file");
    let words = count_words(&text);
    println!("{words} words");
}

fn count_words(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_separated_by_any_whitespace() {
        assert_eq!(count_words("one two\tthree\nfour  five"), 5);
    }

    #[test]
    fn empty_text_has_no_words() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("  \n "), 0);
    }
}
