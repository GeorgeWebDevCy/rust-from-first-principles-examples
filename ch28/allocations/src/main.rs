//! Counting allocations: a global allocator that counts every request for memory,
//! and some common ways to make fewer of them.
use std::alloc::{GlobalAlloc, Layout, System};
use std::borrow::Cow;
use std::io::{BufRead, Cursor};
use std::sync::atomic::{AtomicUsize, Ordering};

/// The system allocator, counting the requests that get memory: `alloc` for new
/// blocks and `realloc` for growing or shrinking one.
struct Counting;

static REQUESTS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every method passes its arguments to the system allocator unchanged, so
// `Counting` keeps all of `System`'s promises.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        REQUESTS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: the caller's promises about `layout` are passed on.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: as above.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        REQUESTS.fetch_add(1, Ordering::Relaxed);
        // SAFETY: as above.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

/// Runs `f`, and returns its result with the number of allocations it made.
fn count<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = REQUESTS.load(Ordering::Relaxed);
    let result = f();
    (result, REQUESTS.load(Ordering::Relaxed) - before)
}

fn words() -> Vec<String> {
    (0..100)
        .map(|i| {
            if i % 10 == 0 {
                format!("Harbour{i}")
            } else {
                format!("fog{i}")
            }
        })
        .collect()
}

fn growing() {
    let (_, pushed) = count(|| {
        let mut numbers = Vec::new();
        for n in 0..1000 {
            numbers.push(n);
        }
        numbers
    });
    let (_, reserved) = count(|| {
        let mut numbers = Vec::with_capacity(1000);
        for n in 0..1000 {
            numbers.push(n);
        }
        numbers
    });
    let (_, collected) = count(|| (0..1000).collect::<Vec<i32>>());
    println!("1,000 pushes: {pushed} allocations");
    println!("with_capacity, then 1,000 pushes: {reserved}");
    println!("collect from a range: {collected}");
}

fn building(words: &[String]) {
    let (_, formatted) = count(|| {
        let mut text = String::new();
        for word in words {
            text = format!("{text}{word} ");
        }
        text
    });
    let (_, pushed) = count(|| {
        let mut text = String::new();
        for word in words {
            text.push_str(word);
            text.push(' ');
        }
        text
    });
    let (_, reserved) = count(|| {
        let length = words.iter().map(|word| word.len() + 1).sum();
        let mut text = String::with_capacity(length);
        for word in words {
            text.push_str(word);
            text.push(' ');
        }
        text
    });
    let (_, joined) = count(|| words.join(" "));
    println!("100 words with format!: {formatted} allocations");
    println!("100 words with push_str: {pushed}");
    println!("100 words into a reserved String: {reserved}");
    println!("100 words with join: {joined}");
}

fn longest_owned(words: &[String]) -> Option<String> {
    words.iter().max_by_key(|word| word.len()).cloned()
}

fn longest(words: &[String]) -> Option<&str> {
    words
        .iter()
        .max_by_key(|word| word.len())
        .map(String::as_str)
}

/// Lower case, allocating only for words that have an upper-case letter.
fn lower(word: &str) -> Cow<'_, str> {
    if word.chars().any(char::is_uppercase) {
        Cow::Owned(word.to_lowercase())
    } else {
        Cow::Borrowed(word)
    }
}

fn borrowing(words: &[String]) {
    let (_, cloned) = count(|| longest_owned(words));
    let (_, borrowed) = count(|| longest(words).map(str::len));
    let (_, lowered) = count(|| {
        words
            .iter()
            .map(|word| word.to_lowercase().len())
            .sum::<usize>()
    });
    let (_, cows) = count(|| words.iter().map(|word| lower(word).len()).sum::<usize>());
    println!("longest word, cloned: {cloned} allocation");
    println!("longest word, borrowed: {borrowed}");
    println!("lower case, to_lowercase for every word: {lowered}");
    println!("lower case, Cow: {cows}");
}

fn reusing() {
    let text: String = (0..100).map(|i| format!("line {i}\n")).collect();
    let (lines, fresh) = count(|| Cursor::new(text.as_bytes()).lines().count());
    let (reused_lines, reused) = count(|| {
        let mut reader = Cursor::new(text.as_bytes());
        let mut line = String::new();
        let mut lines = 0;
        while reader.read_line(&mut line).unwrap() > 0 {
            lines += 1;
            line.clear();
        }
        lines
    });
    assert_eq!(lines, reused_lines);
    println!("{lines} lines with lines(): {fresh} allocations");
    println!("{lines} lines into one buffer: {reused}");
}

fn main() {
    let words = words();
    growing();
    building(&words);
    borrowing(&words);
    reusing();
}
