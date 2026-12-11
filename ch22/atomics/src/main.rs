//! Atomics: numbers and flags that threads change without a lock. And values set once.
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{LazyLock, OnceLock};
use std::thread;
use std::time::Duration;

/// A count every thread can add to.
static WORDS_SEEN: AtomicUsize = AtomicUsize::new(0);

/// Built by the first thread that uses it; every other thread waits and shares it.
static STOP_WORDS: LazyLock<Vec<&str>> = LazyLock::new(|| {
    println!("(building the stop-word list)");
    vec!["a", "and", "over", "the"]
});

fn main() {
    let lines = [
        "fog over the harbour",
        "the ships go out",
        "a storm rolls in",
    ];
    thread::scope(|s| {
        for line in lines {
            s.spawn(move || {
                let words = line.split_whitespace().count();
                WORDS_SEEN.fetch_add(words, Ordering::Relaxed);
            });
        }
    });
    println!("words seen: {}", WORDS_SEEN.load(Ordering::Relaxed));

    // Read-modify-write operations happen as one step: here, a running maximum.
    let longest = AtomicUsize::new(0);
    thread::scope(|s| {
        for line in lines {
            s.spawn(|| longest.fetch_max(line.len(), Ordering::Relaxed));
        }
    });
    println!("longest line: {} bytes", longest.load(Ordering::Relaxed));

    // A flag that tells a worker to stop.
    let stop = AtomicBool::new(false);
    let rounds = thread::scope(|s| {
        let worker = s.spawn(|| {
            let mut rounds = 0u64;
            loop {
                rounds += 1;
                if stop.load(Ordering::Acquire) {
                    return rounds;
                }
                thread::sleep(Duration::from_millis(1));
            }
        });
        thread::sleep(Duration::from_millis(20));
        stop.store(true, Ordering::Release);
        worker.join().unwrap()
    });
    println!(
        "the worker stopped after at least one round: {}",
        rounds >= 1
    );

    // OnceLock: set at most once, by any thread.
    let title = OnceLock::new();
    println!("first set: {:?}", title.set("The Lighthouse"));
    println!("second set: {:?}", title.set("Another"));
    println!("title: {}", title.get().unwrap());

    // LazyLock: built on first use, once, whichever thread gets there first.
    println!("before the first use");
    let stops: Vec<bool> = thread::scope(|s| {
        let checks: Vec<_> = ["the", "fog", "and"]
            .into_iter()
            .map(|word| s.spawn(move || STOP_WORDS.contains(&word)))
            .collect();
        checks.into_iter().map(|c| c.join().unwrap()).collect()
    });
    println!("stop words? {stops:?}");
}
