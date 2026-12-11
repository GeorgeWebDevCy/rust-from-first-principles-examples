// An allocator that breaks its promises breaks every program that uses it, so
// `GlobalAlloc` is an unsafe trait.
use std::alloc::{GlobalAlloc, Layout, System};

struct Counting;

impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn main() {}
