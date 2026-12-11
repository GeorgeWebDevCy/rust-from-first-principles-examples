//! Chapter 27 exercises: worked answers, checked by the tests at the bottom.
//!
//! The C side of Exercise 3 lives in `c/stats.c`; the C standard library supplies
//! `strlen` and `qsort`.

use std::cmp::Ordering;
use std::ffi::{CStr, CString, c_char, c_int, c_void};

unsafe extern "C" {
    fn strlen(s: *const c_char) -> usize;
    fn qsort(
        base: *mut c_void,
        count: usize,
        size: usize,
        compare: unsafe extern "C" fn(*const c_void, *const c_void) -> c_int,
    );
    fn stats_min_max(values: *const c_int, len: usize, min: *mut c_int, max: *mut c_int) -> c_int;
}

/// Exercise 1 (★): a safe wrapper around C's `strlen`.
///
/// Taking `&CStr` means the caller has already proved there is a NUL at the end
/// and none before it, which is exactly what `strlen` needs.
pub fn c_length(text: &CStr) -> usize {
    // SAFETY: a `CStr` always points to a NUL-terminated run of bytes that lives
    // at least as long as the borrow.
    unsafe { strlen(text.as_ptr()) }
}

/// Exercise 2 (★): a point C can share, and a function C can call.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Returns the distance between two points. Exported under its own name, so a C
/// program can declare `double point_distance(Point a, Point b);` and call it.
#[unsafe(no_mangle)]
pub extern "C" fn point_distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Exercise 3 (★★): the smallest and largest value, found by C.
pub fn min_max(values: &[i32]) -> Option<(i32, i32)> {
    let mut min = 0;
    let mut max = 0;
    // SAFETY: the pointer and length come from one slice; `min` and `max` are
    // valid places to write, and C writes nothing when the length is 0.
    let found = unsafe { stats_min_max(values.as_ptr(), values.len(), &mut min, &mut max) };
    (found != 0).then_some((min, max))
}

/// The comparison function C's `qsort` calls back into.
unsafe extern "C" fn compare_i32(a: *const c_void, b: *const c_void) -> c_int {
    // SAFETY: `sort_with_qsort` hands `qsort` an array of `i32`, so every
    // pointer `qsort` passes back points to one of them.
    let (a, b) = unsafe { (*a.cast::<i32>(), *b.cast::<i32>()) };
    match a.cmp(&b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// Exercise 4 (★★): sorts with C's `qsort` and a Rust comparison function.
pub fn sort_with_qsort(values: &mut [i32]) {
    // SAFETY: the pointer, count and element size all describe `values`, and
    // `compare_i32` reads elements of exactly that type.
    unsafe {
        qsort(
            values.as_mut_ptr().cast(),
            values.len(),
            size_of::<i32>(),
            compare_i32,
        );
    }
}

/// Exercise 5 (★★): returns a new upper-case copy of a C string, or null if the
/// input is null or not UTF-8. The caller frees the result with `shout_free`.
///
/// # Safety
///
/// `text` must be null or point to a NUL-terminated string that stays valid
/// during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shout(text: *const c_char) -> *mut c_char {
    if text.is_null() {
        return std::ptr::null_mut();
    }
    // SAFETY: the caller promised a valid NUL-terminated string.
    let text = unsafe { CStr::from_ptr(text) };
    let Ok(text) = text.to_str() else {
        return std::ptr::null_mut();
    };
    // An upper-case copy of a string without NUL bytes has none either.
    CString::new(text.to_uppercase()).map_or(std::ptr::null_mut(), CString::into_raw)
}

/// Frees a string `shout` returned. Passing null does nothing.
///
/// # Safety
///
/// `text` must be null or a pointer `shout` returned that has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn shout_free(text: *mut c_char) {
    if !text.is_null() {
        // SAFETY: the pointer came from `CString::into_raw` in `shout`.
        drop(unsafe { CString::from_raw(text) });
    }
}

/// Exercise 6 (★★★): a stack C code holds only through a pointer.
pub struct Stack {
    items: Vec<i64>,
}

/// Creates an empty stack. Free it with `stack_free`.
#[unsafe(no_mangle)]
pub extern "C" fn stack_new() -> *mut Stack {
    Box::into_raw(Box::new(Stack { items: Vec::new() }))
}

/// Frees a stack. Passing null does nothing.
///
/// # Safety
///
/// `stack` must be null or a pointer from `stack_new` that has not been freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stack_free(stack: *mut Stack) {
    if !stack.is_null() {
        // SAFETY: the pointer came from `Box::into_raw` in `stack_new`.
        drop(unsafe { Box::from_raw(stack) });
    }
}

/// Pushes a value. Returns `false` if `stack` is null.
///
/// # Safety
///
/// `stack` must be null or a live pointer from `stack_new`, not in use elsewhere
/// during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stack_push(stack: *mut Stack, value: i64) -> bool {
    // SAFETY: the caller promised a live, unshared stack or null.
    let Some(stack) = (unsafe { stack.as_mut() }) else {
        return false;
    };
    stack.items.push(value);
    true
}

/// Pops the top value into `*out`. Returns `false`, writing nothing, if the
/// stack is empty or either pointer is null.
///
/// # Safety
///
/// `stack` must be null or a live pointer from `stack_new`, not in use elsewhere
/// during the call; `out` must be null or valid to write an `i64` to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stack_pop(stack: *mut Stack, out: *mut i64) -> bool {
    // SAFETY: as promised by the caller.
    let Some(stack) = (unsafe { stack.as_mut() }) else {
        return false;
    };
    if out.is_null() {
        return false;
    }
    match stack.items.pop() {
        Some(value) => {
            // SAFETY: `out` is not null and the caller promised it is writable.
            unsafe { out.write(value) };
            true
        }
        None => false,
    }
}

/// Returns how many values the stack holds, or 0 for null.
///
/// # Safety
///
/// `stack` must be null or a live pointer from `stack_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn stack_len(stack: *const Stack) -> usize {
    // SAFETY: as promised by the caller.
    unsafe { stack.as_ref() }.map_or(0, |stack| stack.items.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exercise_1_measures_c_strings() {
        assert_eq!(c_length(c"harbour"), 7);
        assert_eq!(c_length(c""), 0);
        assert_eq!(c_length(c"fog over the bay"), 16);
    }

    #[test]
    fn exercise_2_measures_distance() {
        let a = Point { x: 0.0, y: 0.0 };
        let b = Point { x: 3.0, y: 4.0 };
        assert_eq!(point_distance(a, b), 5.0);
        assert_eq!(point_distance(b, b), 0.0);
        assert_eq!(size_of::<Point>(), 16);
    }

    #[test]
    fn exercise_3_finds_min_and_max() {
        assert_eq!(min_max(&[4, -2, 9, 0]), Some((-2, 9)));
        assert_eq!(min_max(&[7]), Some((7, 7)));
        assert_eq!(min_max(&[]), None);
    }

    #[test]
    fn exercise_4_sorts_with_qsort() {
        let mut values = [5, -1, 3, 3, 0, 12, -7];
        sort_with_qsort(&mut values);
        assert_eq!(values, [-7, -1, 0, 3, 3, 5, 12]);
        let mut empty: [i32; 0] = [];
        sort_with_qsort(&mut empty);
    }

    #[test]
    fn exercise_5_shouts_and_frees() {
        unsafe {
            let loud = shout(c"gulls ahead".as_ptr());
            assert!(!loud.is_null());
            assert_eq!(CStr::from_ptr(loud), c"GULLS AHEAD");
            shout_free(loud);

            assert!(shout(std::ptr::null()).is_null());
            let not_utf8 = [0xff_u8, 0];
            assert!(shout(not_utf8.as_ptr().cast()).is_null());
            shout_free(std::ptr::null_mut());
        }
    }

    #[test]
    fn exercise_6_stack_through_a_handle() {
        unsafe {
            let stack = stack_new();
            assert!(stack_push(stack, 1));
            assert!(stack_push(stack, 2));
            assert_eq!(stack_len(stack), 2);

            let mut out = 0;
            assert!(stack_pop(stack, &mut out));
            assert_eq!(out, 2);
            assert!(stack_pop(stack, &mut out));
            assert_eq!(out, 1);
            assert!(!stack_pop(stack, &mut out));
            assert!(!stack_pop(stack, std::ptr::null_mut()));
            stack_free(stack);

            assert!(!stack_push(std::ptr::null_mut(), 3));
            assert_eq!(stack_len(std::ptr::null()), 0);
            stack_free(std::ptr::null_mut());
        }
    }
}
