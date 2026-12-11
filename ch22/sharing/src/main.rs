//! Sharing data between threads: `Arc` to own it, `Mutex` and `RwLock` to change it.
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;

fn main() {
    // Arc is an Rc whose count threads can share.
    let text = Arc::new(String::from("fog over the harbour"));
    let mut handles = Vec::new();
    for i in 0..3 {
        let text = Arc::clone(&text);
        handles.push(thread::spawn(move || {
            format!("thread {i} sees {} bytes", text.len())
        }));
    }
    for handle in handles {
        println!("{}", handle.join().unwrap());
    }
    println!("owners now: {}", Arc::strong_count(&text));

    // A Mutex lets one thread at a time change its value, through a guard.
    let counts: Arc<Mutex<HashMap<String, usize>>> = Arc::default();
    let mut handles = Vec::new();
    for line in ["fog and ships", "ships and gulls", "fog"] {
        let counts = Arc::clone(&counts);
        handles.push(thread::spawn(move || {
            for word in line.split_whitespace() {
                let mut counts = counts.lock().unwrap();
                *counts.entry(word.to_string()).or_insert(0) += 1;
            } // the guard is dropped here, unlocking the mutex
        }));
    }
    for handle in handles {
        handle.join().unwrap();
    }
    let mut totals: Vec<(String, usize)> = counts.lock().unwrap().clone().into_iter().collect();
    totals.sort();
    println!("{totals:?}");

    // A thread that panics while holding the lock poisons it.
    let shared = Arc::new(Mutex::new(vec![1, 2, 3]));
    let other = Arc::clone(&shared);
    let result = thread::spawn(move || {
        let mut numbers = other.lock().unwrap();
        numbers.push(4);
        panic!("failed halfway through an update");
    })
    .join();
    println!("thread failed: {}", result.is_err());
    println!("poisoned: {}", shared.is_poisoned());
    let numbers = shared
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    println!("the data is still there: {:?}", *numbers);

    // An RwLock allows many readers at once, or one writer.
    let font = RwLock::new(String::from("Serif"));
    let seen: Vec<String> = thread::scope(|s| {
        let readers: Vec<_> = (0..3)
            .map(|_| s.spawn(|| font.read().unwrap().clone()))
            .collect();
        readers.into_iter().map(|r| r.join().unwrap()).collect()
    });
    println!("readers saw {seen:?}");
    font.write().unwrap().push_str(" Bold");
    println!("after the write: {}", font.read().unwrap());
}
