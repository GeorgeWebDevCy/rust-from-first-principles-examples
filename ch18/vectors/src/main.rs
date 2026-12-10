//! `Vec` and `VecDeque`: how they grow, and what each operation costs.
use std::collections::VecDeque;
use std::mem::size_of;

fn main() {
    // A `Vec` is three words: a pointer to the heap, a capacity and a length.
    println!("size_of::<Vec<u64>>() = {} bytes", size_of::<Vec<u64>>());

    // Pushing past the capacity reallocates, roughly doubling it.
    let mut v: Vec<u32> = Vec::new();
    let mut last_capacity = v.capacity();
    print!("capacity grows:");
    for i in 0..100 {
        v.push(i);
        if v.capacity() != last_capacity {
            last_capacity = v.capacity();
            print!(" {last_capacity}");
        }
    }
    println!();

    // If you know the size, ask for it up front: one allocation instead of six.
    let mut exact: Vec<u32> = Vec::with_capacity(100);
    exact.extend(0..100);
    println!(
        "with_capacity(100): len {} capacity {}",
        exact.len(),
        exact.capacity()
    );

    // Removing from the front shifts everything; `swap_remove` doesn't, but
    // changes the order.
    let mut letters = vec!['a', 'b', 'c', 'd', 'e'];
    let first = letters.remove(0);
    println!("remove(0) = {first}, left {letters:?}");
    let second = letters.swap_remove(0);
    println!("swap_remove(0) = {second}, left {letters:?}");

    // Sorted vectors support binary search, and `dedup` removes adjacent repeats.
    let mut ids = vec![42, 7, 19, 7, 3, 42, 42];
    ids.sort_unstable();
    ids.dedup();
    println!("sorted, deduplicated: {ids:?}");
    println!(
        "binary_search(19) = {:?}, binary_search(20) = {:?}",
        ids.binary_search(&19),
        ids.binary_search(&20)
    );

    // `drain` removes a range and hands it out; `truncate` drops the tail.
    let mut log: Vec<String> = (1..=6).map(|i| format!("event {i}")).collect();
    let oldest: Vec<String> = log.drain(..2).collect();
    log.truncate(3);
    println!("drained {oldest:?}, kept {log:?}");

    // A `VecDeque` is a ring buffer: cheap pushes and pops at both ends.
    let mut recent: VecDeque<&str> = VecDeque::with_capacity(3);
    for page in ["home", "search", "results", "book", "checkout"] {
        if recent.len() == 3 {
            recent.pop_front();
        }
        recent.push_back(page);
    }
    println!("last three pages: {recent:?}");
    recent.push_front("start");
    recent.rotate_left(1);
    println!("after push_front and rotate_left: {recent:?}");
    // The items may wrap around the end of the buffer; `make_contiguous` fixes
    // that, so the deque can be used as one slice.
    let all: &mut [&str] = recent.make_contiguous();
    all.sort_unstable();
    println!("sorted in place: {recent:?}");
}
