//! Unicode normalisation: one character, two spellings.
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

fn main() {
    // "é" can be one code point, or "e" followed by a combining acute accent.
    let composed = "caf\u{e9}";
    let decomposed = "cafe\u{301}";
    println!("{composed} == {decomposed}: {}", composed == decomposed);
    println!(
        "chars: {:?} and {:?}",
        composed.chars().count(),
        decomposed.chars().count()
    );

    // Normalising both to the same form makes them equal.
    let a: String = composed.nfc().collect();
    let b: String = decomposed.nfc().collect();
    println!("after NFC: {}", a == b);
    let d: String = composed.nfd().collect();
    println!("NFD of {composed}: {:?}", d.chars().collect::<Vec<char>>());

    // NFD, then dropping combining marks, removes accents.
    let plain: String = "Crème brûlée, Ὀδυσσεύς"
        .nfd()
        .filter(|&c| !is_combining_mark(c))
        .collect();
    println!("without accents: {plain}");

    // NFKC also folds "compatibility" variants into their plain forms.
    let fancy = "ﬁle №5 ①";
    println!("NFC:  {}", fancy.nfc().collect::<String>());
    println!("NFKC: {}", fancy.nfkc().collect::<String>());

    // `is_alphanumeric` is false for a combining mark, so a naive tokenizer
    // splits a decomposed word in two.
    let pieces: Vec<&str> = decomposed
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    println!("naive split of the decomposed word: {pieces:?}");
}
