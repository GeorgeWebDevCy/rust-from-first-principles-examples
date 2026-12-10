use ch12_properties::{decode, decode_one_digit, encode};
use proptest::prelude::*;

#[test]
fn examples() {
    assert_eq!(encode("aaab"), "3a1b");
    assert_eq!(decode("3a1b"), "aaab");
    assert_eq!(decode_one_digit("3a1b"), "aaab");
    assert_eq!(encode(""), "");
}

proptest! {
    #[test]
    fn decoding_reverses_encoding(text in "[a-z ]{0,40}") {
        prop_assert_eq!(decode(&encode(&text)), text);
    }
}

/// Strings made of runs: up to 6 runs of 1 to 14 copies of `a`, `b` or `c`.
/// Random strings almost never contain long runs, so they would miss the bug below.
fn runs() -> impl Strategy<Value = String> {
    prop::collection::vec(("[abc]", 1usize..15), 0..6)
        .prop_map(|runs| runs.iter().map(|(c, n)| c.repeat(*n)).collect())
}

proptest! {
    #[test]
    fn decoding_reverses_encoding_of_long_runs(text in runs()) {
        prop_assert_eq!(decode(&encode(&text)), text);
    }

    #[test]
    fn encoding_never_repeats_a_character(text in "[ab]{0,40}") {
        let encoded = encode(&text);
        let letters: Vec<char> = encoded.chars().filter(|c| !c.is_ascii_digit()).collect();
        for pair in letters.windows(2) {
            prop_assert_ne!(pair[0], pair[1]);
        }
    }

    #[test]
    fn plain_strings_miss_the_one_digit_bug(text in "[a-z]{0,40}") {
        // Passes almost always, which is the point: see Section 12.4.
        prop_assume!(!text.as_bytes().windows(10).any(|w| w.iter().all(|&b| b == w[0])));
        prop_assert_eq!(decode_one_digit(&encode(&text)), text);
    }

    #[test]
    #[ignore = "fails on purpose: see Section 12.4"]
    fn runs_expose_the_one_digit_bug(text in runs()) {
        prop_assert_eq!(decode_one_digit(&encode(&text)), text);
    }
}
