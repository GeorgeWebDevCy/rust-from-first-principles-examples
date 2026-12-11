//! How many allocations analysing a document makes. Its own test binary, because a
//! global allocator applies to a whole program.
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use lumen_core::Index;

struct Counting;

thread_local! {
    static REQUESTS: Cell<usize> = const { Cell::new(0) };
}

fn record() {
    let _ = REQUESTS.try_with(|requests| requests.set(requests.get() + 1));
}

// SAFETY: every method passes its arguments to the system allocator unchanged.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        record();
        // SAFETY: the caller's promises about `layout` are passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        record();
        // SAFETY: as above.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn allocations<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = REQUESTS.with(Cell::get);
    let result = f();
    (result, REQUESTS.with(Cell::get) - before)
}

#[test]
fn analysing_allocates_per_term_not_per_word() {
    // 2,000 words, but only 100 different ones.
    let text: String = (0..2000).map(|i| format!("w{} ", i % 100)).collect();
    let index = Index::new();
    let (_, count) = allocations(|| index.analyse("notes.txt", text));
    println!("analysing 2,000 words of 100 terms: {count} allocations");
    assert!(count < 200, "{count} allocations");
}
