//! Starting threads, waiting for them, and getting their results back.
use std::thread;

fn main() {
    // A thread runs a closure. `join` waits for it and returns what it returned.
    let handle = thread::spawn(|| (1..=1_000_000u64).sum::<u64>());
    println!("main carries on while the thread works");
    let total = handle.join().unwrap();
    println!("sum: {total}");

    // `move` gives each thread its own data. Joining in order gives results in order.
    let words = vec!["fog", "harbour", "ships"];
    let mut handles = Vec::new();
    for (i, word) in words.into_iter().enumerate() {
        handles.push(thread::spawn(move || (i, word.to_uppercase())));
    }
    for handle in handles {
        let (i, upper) = handle.join().unwrap();
        println!("thread {i}: {upper}");
    }

    // A panic ends only its own thread, and `join` reports it as an `Err`.
    let failing = thread::spawn(|| {
        let empty: Vec<u32> = Vec::new();
        empty[0]
    });
    match failing.join() {
        Ok(value) => println!("got {value}"),
        Err(_) => println!("the thread panicked; main carries on"),
    }

    // Scoped threads may borrow local data: the scope waits for all of them.
    let lines = [
        "fog over the harbour",
        "the ships go out",
        "a storm rolls in from the sea",
        "no ships leave tonight",
    ];
    let (first, second) = lines.split_at(2);
    let (a, b) = thread::scope(|s| {
        let a = s.spawn(|| {
            first
                .iter()
                .map(|l| l.split_whitespace().count())
                .sum::<usize>()
        });
        let b = s.spawn(|| {
            second
                .iter()
                .map(|l| l.split_whitespace().count())
                .sum::<usize>()
        });
        (a.join().unwrap(), b.join().unwrap())
    });
    println!("words: {a} + {b} = {}", a + b);

    // Each thread may even borrow a different part of a value mutably.
    let mut counts = [0; 4];
    thread::scope(|s| {
        for (count, line) in counts.iter_mut().zip(lines) {
            s.spawn(move || *count = line.len());
        }
    });
    println!("line lengths: {counts:?}");
}
