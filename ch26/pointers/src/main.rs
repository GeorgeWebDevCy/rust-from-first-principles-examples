//! Raw pointers: making one is safe; reading or writing through one is not.
use std::ptr;

/// Splits a slice into two mutable halves at `mid`, as the standard library's
/// `split_at_mut` does. The borrow checker can't see that the halves don't overlap,
/// so the body needs `unsafe`; the function itself is safe to call.
fn split_at_mut(values: &mut [i32], mid: usize) -> (&mut [i32], &mut [i32]) {
    let len = values.len();
    assert!(mid <= len, "mid is past the end");
    let start = values.as_mut_ptr();
    // SAFETY: `start..start + mid` and `start + mid..start + len` are inside the
    // slice, because `mid <= len`, and they don't overlap. Both borrow from `values`,
    // so neither can outlive it, and `values` can't be used while they exist.
    unsafe {
        (
            std::slice::from_raw_parts_mut(start, mid),
            std::slice::from_raw_parts_mut(start.add(mid), len - mid),
        )
    }
}

fn main() {
    let mut depth = 12;
    // Two raw pointers to the same place, one mutable and one read-only, made from
    // it. Making them is safe: a raw pointer promises nothing.
    let writer = &raw mut depth;
    let reader = writer.cast_const();
    // SAFETY: both point to `depth`, which is alive, and no reference to it is in use.
    unsafe {
        *writer += 1;
        println!("depth through the reader: {}", *reader);
    }

    // A raw pointer can be null. `as_ref` turns it into an `Option<&T>`.
    let nothing: *const i32 = ptr::null();
    println!("null? {}", nothing.is_null());
    // SAFETY: `as_ref` checks for null; a non-null pointer here would have to be valid.
    println!("as_ref: {:?}", unsafe { nothing.as_ref() });

    // Pointer arithmetic moves by whole elements, not bytes.
    let tides = [4.5, 3.0, 5.25, 2.75];
    let first = tides.as_ptr();
    let mut total = 0.0;
    for i in 0..tides.len() {
        // SAFETY: `i < tides.len()`, so `first + i` is inside the array.
        total += unsafe { *first.add(i) };
    }
    println!("total of {} tides: {total}", tides.len());
    println!("size of one f64: {} bytes", size_of::<f64>());

    // Reading and writing values by pointer, without references.
    let mut a = String::from("fog");
    let mut b = String::from("harbour");
    // SAFETY: both pointers come from live, distinct variables.
    unsafe { ptr::swap(&raw mut a, &raw mut b) };
    println!("after swap: a = {a:?}, b = {b:?}");

    let mut numbers = [1, 2, 3, 4, 5, 6];
    let (left, right) = split_at_mut(&mut numbers, 2);
    left[0] = 10;
    right[0] = 30;
    println!("halves: {left:?} {right:?}");
    println!("numbers: {numbers:?}");
}
