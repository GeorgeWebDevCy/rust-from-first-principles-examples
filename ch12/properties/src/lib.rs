//! Chapter 12: run-length encoding, a good subject for property tests.

/// Encodes runs of repeated characters as a count and the character:
/// `"aaab"` becomes `"3a1b"`. Digits in the input are not supported.
pub fn encode(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        let mut run = 1;
        while chars.peek() == Some(&c) {
            chars.next();
            run += 1;
        }
        out.push_str(&run.to_string());
        out.push(c);
    }
    out
}

/// Reverses [`encode`].
pub fn decode(encoded: &str) -> String {
    let mut out = String::new();
    let mut count = String::new();
    for c in encoded.chars() {
        if c.is_ascii_digit() {
            count.push(c);
        } else {
            let run: usize = count.parse().unwrap_or(1);
            out.extend(std::iter::repeat_n(c, run));
            count.clear();
        }
    }
    out
}

/// A first attempt at decoding that reads only one digit of each count.
/// It passes the obvious tests; the property test finds the bug.
pub fn decode_one_digit(encoded: &str) -> String {
    let mut out = String::new();
    let mut chars = encoded.chars();
    while let (Some(digit), Some(c)) = (chars.next(), chars.next()) {
        let run = digit.to_digit(10).unwrap_or(1) as usize;
        out.extend(std::iter::repeat_n(c, run));
    }
    out
}
