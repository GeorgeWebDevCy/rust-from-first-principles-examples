//! A Rust library with a C interface: a word tally that C code creates, fills, asks
//! and frees through functions, never touching its fields. The header C includes,
//! `include/tally.h`, is generated from this file by cbindgen, and a test checks it's
//! up to date.
use std::collections::HashMap;
use std::ffi::{CStr, CString, c_char, c_int};
use std::ptr;

/// Counts of words. C only ever sees a pointer to it.
#[derive(Default)]
pub struct Tally {
    counts: HashMap<String, u32>,
}

impl Tally {
    fn add(&mut self, text: &str) -> usize {
        let mut added = 0;
        for word in text.split(|c: char| !c.is_alphanumeric()) {
            if !word.is_empty() {
                *self.counts.entry(word.to_lowercase()).or_insert(0) += 1;
                added += 1;
            }
        }
        added
    }

    fn most_common(&self) -> Option<(&str, u32)> {
        self.counts
            .iter()
            .map(|(word, &count)| (word.as_str(), count))
            .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(a.0)))
    }
}

/// Makes an empty tally. Free it with `tally_free`.
#[unsafe(no_mangle)]
pub extern "C" fn tally_new() -> *mut Tally {
    Box::into_raw(Box::new(Tally::default()))
}

/// Frees a tally made by `tally_new`. Does nothing if `tally` is null.
///
/// # Safety
///
/// `tally` must be null or come from `tally_new`, and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tally_free(tally: *mut Tally) {
    if !tally.is_null() {
        // SAFETY: the caller promises it came from `tally_new` (`Box::into_raw`) and
        // hasn't been freed, so rebuilding the box frees it once.
        drop(unsafe { Box::from_raw(tally) });
    }
}

/// Counts the words of a NUL-terminated UTF-8 string. Returns how many words were
/// added, or -1 if either pointer is null or the text isn't UTF-8.
///
/// # Safety
///
/// `tally` must be a live tally from `tally_new`, which nothing else uses during the
/// call, and `text` must be null or a NUL-terminated string.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tally_add(tally: *mut Tally, text: *const c_char) -> c_int {
    if tally.is_null() || text.is_null() {
        return -1;
    }
    // SAFETY: both pointers are non-null, and the caller promises they're valid.
    let (tally, text) = unsafe { (&mut *tally, CStr::from_ptr(text)) };
    match text.to_str() {
        Ok(text) => c_int::try_from(tally.add(text)).unwrap_or(c_int::MAX),
        Err(_) => -1,
    }
}

/// How many times `word` has been counted, ignoring case, or 0 if either pointer is
/// null or `word` isn't UTF-8.
///
/// # Safety
///
/// As for `tally_add`, except that the tally is only read.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tally_count(tally: *const Tally, word: *const c_char) -> u32 {
    if tally.is_null() || word.is_null() {
        return 0;
    }
    // SAFETY: both pointers are non-null, and the caller promises they're valid.
    let (tally, word) = unsafe { (&*tally, CStr::from_ptr(word)) };
    word.to_str()
        .ok()
        .and_then(|word| tally.counts.get(&word.to_lowercase()))
        .copied()
        .unwrap_or(0)
}

/// The most common word (the alphabetically first of equals), as a new string that
/// the caller must free with `tally_string_free`, or null if the tally is empty.
///
/// # Safety
///
/// `tally` must be null or a live tally from `tally_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tally_most_common(tally: *const Tally) -> *mut c_char {
    if tally.is_null() {
        return ptr::null_mut();
    }
    // SAFETY: non-null, and the caller promises it's a live tally.
    let tally = unsafe { &*tally };
    match tally.most_common() {
        // Words come from splitting on non-alphanumeric characters, so they never
        // contain a NUL byte, and `CString::new` can't fail.
        Some((word, _)) => CString::new(word).map_or(ptr::null_mut(), CString::into_raw),
        None => ptr::null_mut(),
    }
}

/// Frees a string returned by `tally_most_common`. Does nothing if `text` is null.
///
/// # Safety
///
/// `text` must be null or come from `tally_most_common`, and not have been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tally_string_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: it came from `CString::into_raw`, and is freed once.
        drop(unsafe { CString::from_raw(text) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_c_interface_works_from_rust() {
        let tally = tally_new();
        // SAFETY: `tally` is live until `tally_free`, and the strings are literals.
        unsafe {
            assert_eq!(tally_add(tally, c"Fog, fog and the harbour.".as_ptr()), 5);
            assert_eq!(tally_count(tally, c"FOG".as_ptr()), 2);
            assert_eq!(tally_count(tally, c"gulls".as_ptr()), 0);
            let word = tally_most_common(tally);
            assert_eq!(CStr::from_ptr(word).to_str(), Ok("fog"));
            tally_string_free(word);
            assert_eq!(tally_add(tally, ptr::null()), -1);
            tally_free(tally);
        }
    }

    #[test]
    fn invalid_utf8_is_refused() {
        let tally = tally_new();
        let bytes = b"caf\xe9\0";
        // SAFETY: `bytes` ends with a NUL; `tally` is freed once.
        unsafe {
            assert_eq!(tally_add(tally, bytes.as_ptr().cast()), -1);
            assert!(tally_most_common(tally).is_null());
            tally_free(tally);
        }
    }
}
