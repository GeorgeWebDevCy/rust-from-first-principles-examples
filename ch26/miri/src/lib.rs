//! Two functions with undefined behaviour, which pass when tested normally. Their
//! tests are ignored by `cargo test`; run them under Miri to see the bugs caught:
//!
//! ```text
//! cargo +nightly miri test -p ch26-miri -- --ignored
//! ```

/// Returns the length of the first word, after pushing a new word. The pointer to the
/// first word is taken before the push, which may move the vector's contents.
pub fn first_len_after_push(words: &mut Vec<String>, new: &str) -> usize {
    let first = &raw const words[0];
    words.push(new.to_string());
    // BUG: if the push reallocated, `first` points to freed memory.
    unsafe { (&*first).len() }
}

/// Adds one to a value through two mutable references made from the same pointer.
pub fn bump_twice(value: &mut i32) {
    let pointer = &raw mut *value;
    // BUG: two `&mut` to the same place, both in use, which Rust's rules forbid.
    let a = unsafe { &mut *pointer };
    let b = unsafe { &mut *pointer };
    *a += 1;
    *b += 1;
}

/// The same, correctly: one reference at a time.
pub fn bump_twice_fixed(value: &mut i32) {
    let pointer = &raw mut *value;
    // SAFETY: each reference is used and finished before the next is made.
    unsafe { *pointer += 1 };
    unsafe { *pointer += 1 };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "undefined behaviour: run under Miri to see it caught"]
    fn use_after_free() {
        let mut words = Vec::with_capacity(1);
        words.push(String::from("harbour"));
        assert_eq!(first_len_after_push(&mut words, "fog"), 7);
    }

    #[test]
    #[ignore = "undefined behaviour: run under Miri to see it caught"]
    fn two_mutable_references() {
        let mut depth = 1;
        bump_twice(&mut depth);
        assert_eq!(depth, 3);
    }

    #[test]
    fn the_fix_passes_under_miri_too() {
        let mut depth = 1;
        bump_twice_fixed(&mut depth);
        assert_eq!(depth, 3);
    }
}
