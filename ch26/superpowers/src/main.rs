//! What `unsafe` allows: the five operations the compiler can't check.
use std::sync::atomic::{AtomicU32, Ordering};

/// Returns the first value without checking that there is one.
///
/// # Safety
///
/// `values` must not be empty.
unsafe fn first_unchecked(values: &[i32]) -> i32 {
    // SAFETY: the caller promises `values` isn't empty, so index 0 exists.
    unsafe { *values.get_unchecked(0) }
}

/// A mutable static: one variable for the whole program, which any thread could
/// change at any time.
static mut VISITS: u32 = 0;

fn visit() -> u32 {
    // SAFETY: this program has one thread, so nothing else uses `VISITS` at the same
    // time. The value is read and written directly, never through a reference.
    unsafe {
        VISITS += 1;
        VISITS
    }
}

/// The safe alternative: an atomic needs no `unsafe` at all.
static SAFE_VISITS: AtomicU32 = AtomicU32::new(0);

/// A raw pointer isn't `Send`, so neither is a struct holding one, until the struct
/// promises it's safe to move between threads.
struct Buffer {
    start: *mut u8,
    len: usize,
}

// SAFETY: a `Buffer` owns the memory `start` points to, and nothing else does, so
// moving it to another thread moves the only way to reach that memory.
unsafe impl Send for Buffer {}

impl Buffer {
    fn new(len: usize) -> Buffer {
        let boxed: Box<[u8]> = vec![0; len].into_boxed_slice();
        Buffer {
            start: Box::into_raw(boxed).cast::<u8>(),
            len,
        }
    }

    fn as_slice(&self) -> &[u8] {
        // SAFETY: `start` and `len` came from a boxed slice that this `Buffer` owns.
        unsafe { std::slice::from_raw_parts(self.start, self.len) }
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: `start` and `len` came from a boxed slice that this `Buffer` owns,
        // and `&mut self` means nothing else is using it.
        unsafe { std::slice::from_raw_parts_mut(self.start, self.len) }
    }
}

impl Drop for Buffer {
    fn drop(&mut self) {
        // SAFETY: rebuilds the box `new` gave up, exactly once, so it's freed.
        drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(self.start, self.len)) });
    }
}

/// A union: every field shares the same memory, and reading one says how to
/// interpret the bytes, which the compiler can't check.
#[repr(C)]
union Bits {
    float: f32,
    int: u32,
}

fn main() {
    let depths = [7, 3, 9];
    // SAFETY: `depths` has three values.
    println!("first: {}", unsafe { first_unchecked(&depths) });

    visit();
    visit();
    println!("visits: {}", visit());
    SAFE_VISITS.fetch_add(1, Ordering::Relaxed);
    println!("safe visits: {}", SAFE_VISITS.load(Ordering::Relaxed));

    let mut buffer = Buffer::new(4);
    let filled = std::thread::spawn(move || {
        buffer.as_mut_slice().copy_from_slice(b"tide");
        buffer
    })
    .join()
    .unwrap();
    let text = std::str::from_utf8(filled.as_slice()).unwrap();
    println!("filled on another thread: {text:?}");

    let bits = Bits { float: 1.0 };
    // SAFETY: every bit pattern is a valid `u32`.
    println!("1.0 as bits: {:#010x}", unsafe { bits.int });
    println!("the same, safely: {:#010x}", 1.0f32.to_bits());
}
