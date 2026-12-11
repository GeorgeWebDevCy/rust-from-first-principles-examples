//! An arena for strings: many small strings copied into a few large blocks, freed
//! together when the arena is dropped. Allocating takes `&self`, so strings already
//! handed out stay borrowed while more are added.
//!
//! ```
//! use lumen_core::arena::StrArena;
//!
//! let arena = StrArena::new();
//! let fog = arena.alloc("fog");
//! let harbour = arena.alloc("harbour");
//! assert_eq!((fog, harbour), ("fog", "harbour"));
//! ```
use std::cell::{Cell, RefCell};
use std::ptr::NonNull;

/// The size of a block, unless a string needs a bigger one.
const BLOCK_SIZE: usize = 4096;

/// Strings copied into blocks the arena owns.
pub struct StrArena {
    /// Every block, each a boxed slice given up with `Box::into_raw`, so that moving
    /// this list never moves or reborrows the bytes that strings point to.
    blocks: RefCell<Vec<NonNull<[u8]>>>,
    /// How many bytes of the newest block are in use.
    used: Cell<usize>,
    /// How many bytes all the strings take.
    bytes: Cell<usize>,
    block_size: usize,
}

impl StrArena {
    pub fn new() -> StrArena {
        StrArena::with_block_size(BLOCK_SIZE)
    }

    /// An arena whose blocks hold `block_size` bytes, or more for longer strings.
    pub fn with_block_size(block_size: usize) -> StrArena {
        assert!(block_size > 0, "blocks need room for at least one byte");
        StrArena {
            blocks: RefCell::new(Vec::new()),
            used: Cell::new(0),
            bytes: Cell::new(0),
            block_size,
        }
    }

    /// Copies `text` into the arena, and returns the copy, which lives as long as the
    /// arena.
    pub fn alloc(&self, text: &str) -> &str {
        let len = text.len();
        if len == 0 {
            return "";
        }
        let mut blocks = self.blocks.borrow_mut();
        let fits = blocks
            .last()
            .is_some_and(|block| block.len() - self.used.get() >= len);
        if !fits {
            let block = vec![0u8; self.block_size.max(len)].into_boxed_slice();
            // SAFETY: `Box::into_raw` never returns null.
            blocks.push(unsafe { NonNull::new_unchecked(Box::into_raw(block)) });
            self.used.set(0);
        }
        let block = *blocks
            .last()
            .expect("a block was just made if there was none");
        // SAFETY: `used + len <= block.len()`, checked or arranged above, so the
        // destination is inside the block. Bytes past `used` have never been handed
        // out, so nothing else refers to them, and `text` can't overlap a block it
        // hasn't been copied to yet.
        let copy = unsafe {
            let start = block.cast::<u8>().as_ptr().add(self.used.get());
            std::ptr::copy_nonoverlapping(text.as_ptr(), start, len);
            std::slice::from_raw_parts(start, len)
        };
        self.used.set(self.used.get() + len);
        self.bytes.set(self.bytes.get() + len);
        // SAFETY: the bytes were copied from a `&str`, so they're UTF-8. They're never
        // written again, and the blocks are freed only when the arena is dropped, which
        // the borrow of `self` prevents while the copy is in use.
        unsafe { std::str::from_utf8_unchecked(copy) }
    }

    /// How many bytes the strings take, not counting unused space in blocks.
    pub fn bytes(&self) -> usize {
        self.bytes.get()
    }

    /// How many blocks the arena has made.
    pub fn blocks(&self) -> usize {
        self.blocks.borrow().len()
    }
}

impl Default for StrArena {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for StrArena {
    fn drop(&mut self) {
        for block in self.blocks.get_mut().drain(..) {
            // SAFETY: each block came from `Box::into_raw` and is freed exactly once.
            // `&mut self` means no string from the arena is still borrowed.
            drop(unsafe { Box::from_raw(block.as_ptr()) });
        }
    }
}

// SAFETY: a `StrArena` owns its blocks, and nothing else points into them except
// strings borrowed from the arena, which can't outlive the borrow. Moving the arena to
// another thread is therefore safe. It isn't `Sync`: `alloc` uses `Cell` and
// `RefCell`, which aren't safe to share between threads.
unsafe impl Send for StrArena {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strings_come_back_unchanged() {
        let arena = StrArena::new();
        let words: Vec<&str> = ["fog", "", "harbour", "phare", "café"]
            .iter()
            .map(|word| arena.alloc(word))
            .collect();
        assert_eq!(words, ["fog", "", "harbour", "phare", "café"]);
        assert_eq!(arena.bytes(), 3 + 7 + 5 + 5);
        assert_eq!(arena.blocks(), 1);
    }

    #[test]
    fn earlier_strings_survive_new_blocks() {
        let arena = StrArena::with_block_size(8);
        let first = arena.alloc("tide");
        let second = arena.alloc("gulls");
        let long = arena.alloc("a string longer than one block");
        let last = arena.alloc("fog");
        assert_eq!(
            [first, second, long, last],
            ["tide", "gulls", "a string longer than one block", "fog"]
        );
        assert_eq!(arena.blocks(), 4);
    }

    #[test]
    fn the_arena_can_move_to_another_thread() {
        let arena = StrArena::with_block_size(4);
        arena.alloc("before");
        let arena = std::thread::spawn(move || {
            arena.alloc("during");
            arena
        })
        .join()
        .unwrap();
        assert_eq!(arena.alloc("after"), "after");
        assert_eq!(arena.bytes(), 17);
    }
}
