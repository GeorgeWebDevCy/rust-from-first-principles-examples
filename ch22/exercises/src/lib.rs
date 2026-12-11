//! Chapter 22 exercises: solutions, checked by the tests at the bottom.
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

// Exercise 1: a parallel sum.

/// The sum of `numbers`, split between `threads` scoped threads.
pub fn parallel_sum(numbers: &[u64], threads: usize) -> u64 {
    if numbers.is_empty() {
        return 0;
    }
    let size = numbers.len().div_ceil(threads.max(1));
    thread::scope(|s| {
        let handles: Vec<_> = numbers
            .chunks(size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<u64>()))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).sum()
    })
}

// Exercise 2: a hit counter.

/// A counter that any number of threads can add to through `&self`.
#[derive(Default)]
pub struct Hits {
    count: AtomicUsize,
}

impl Hits {
    /// Adds one, returning the count before it.
    pub fn hit(&self) -> usize {
        self.count.fetch_add(1, Ordering::Relaxed)
    }

    pub fn get(&self) -> usize {
        self.count.load(Ordering::Relaxed)
    }
}

// Exercise 3: counting words in parallel.

/// How often each word occurs in `lines`, counted by `threads` threads. Each thread
/// counts its share in a map of its own; the maps are merged at the end.
pub fn word_counts(lines: &[&str], threads: usize) -> HashMap<String, usize> {
    let size = lines.len().div_ceil(threads.max(1)).max(1);
    let partial: Vec<HashMap<String, usize>> = thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(size)
            .map(|chunk| {
                s.spawn(move || {
                    let mut counts = HashMap::new();
                    for word in chunk.iter().flat_map(|line| line.split_whitespace()) {
                        *counts.entry(word.to_lowercase()).or_insert(0) += 1;
                    }
                    counts
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut total = HashMap::new();
    for counts in partial {
        for (word, n) in counts {
            *total.entry(word).or_insert(0) += n;
        }
    }
    total
}

// Exercise 4: a pool of workers.

/// Applies `f` to every item on `workers` threads, which take items from a shared
/// queue as they become free. The results come back in the order of `items`.
pub fn map_with_workers<T, R>(items: Vec<T>, workers: usize, f: fn(T) -> R) -> Vec<R>
where
    T: Send + 'static,
    R: Send + 'static,
{
    let count = items.len();
    let (job_sender, job_receiver) = mpsc::channel::<(usize, T)>();
    let (result_sender, result_receiver) = mpsc::channel::<(usize, R)>();
    // Receivers can't be cloned: the workers share one, taking turns through a mutex.
    let jobs = Arc::new(Mutex::new(job_receiver));
    let mut handles = Vec::new();
    for _ in 0..workers.max(1) {
        let jobs = Arc::clone(&jobs);
        let results = result_sender.clone();
        handles.push(thread::spawn(move || {
            loop {
                // The lock is held only while taking a job, not while doing it.
                let job = jobs.lock().unwrap().recv();
                let Ok((index, item)) = job else { break };
                results.send((index, f(item))).unwrap();
            }
        }));
    }
    drop(result_sender);
    for job in items.into_iter().enumerate() {
        job_sender.send(job).unwrap();
    }
    drop(job_sender); // the workers stop once the queue is empty
    let mut slots: Vec<Option<R>> = (0..count).map(|_| None).collect();
    for (index, result) in result_receiver {
        slots[index] = Some(result);
    }
    for handle in handles {
        handle.join().unwrap();
    }
    slots.into_iter().map(Option::unwrap).collect()
}

// Exercise 5: transfers without deadlock.

/// Accounts that threads can move money between.
pub struct Bank {
    accounts: Vec<Mutex<i64>>,
}

impl Bank {
    pub fn new(balances: &[i64]) -> Bank {
        Bank {
            accounts: balances.iter().map(|&b| Mutex::new(b)).collect(),
        }
    }

    /// Moves `amount` from one account to another, if the first has enough. Both
    /// accounts are locked, always the lower-numbered one first, so two opposite
    /// transfers can't each hold one lock and wait for the other.
    pub fn transfer(&self, from: usize, to: usize, amount: i64) -> bool {
        if from == to {
            return false;
        }
        let (first, second) = (from.min(to), from.max(to));
        let mut a = self.accounts[first].lock().unwrap();
        let mut b = self.accounts[second].lock().unwrap();
        let (source, target) = if from == first {
            (&mut *a, &mut *b)
        } else {
            (&mut *b, &mut *a)
        };
        if *source < amount {
            return false;
        }
        *source -= amount;
        *target += amount;
        true
    }

    pub fn total(&self) -> i64 {
        self.accounts.iter().map(|a| *a.lock().unwrap()).sum()
    }
}

// Exercise 6: sorting in parallel.

/// Sorts `values` by merge sort, sorting the two halves on separate threads until
/// the pieces are small.
pub fn parallel_sort<T: Ord + Copy + Send>(values: &mut [T]) {
    if values.len() <= 1_000 {
        values.sort();
        return;
    }
    let middle = values.len() / 2;
    let (left, right) = values.split_at_mut(middle);
    // `join` runs the two halves in parallel, borrowing each half mutably.
    rayon::join(|| parallel_sort(left), || parallel_sort(right));
    let mut merged = Vec::with_capacity(values.len());
    let (mut i, mut j) = (0, middle);
    while i < middle && j < values.len() {
        if values[j] < values[i] {
            merged.push(values[j]);
            j += 1;
        } else {
            merged.push(values[i]);
            i += 1;
        }
    }
    merged.extend_from_slice(&values[i..middle]);
    merged.extend_from_slice(&values[j..]);
    values.copy_from_slice(&merged);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_agree_for_any_number_of_threads() {
        let numbers: Vec<u64> = (1..=10_001).collect();
        for threads in [1, 2, 3, 8, 20_000] {
            assert_eq!(parallel_sum(&numbers, threads), 50_015_001);
        }
        assert_eq!(parallel_sum(&[], 4), 0);
    }

    #[test]
    fn no_hit_is_lost() {
        let hits = Hits::default();
        thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| {
                    for _ in 0..1_000 {
                        hits.hit();
                    }
                });
            }
        });
        assert_eq!(hits.get(), 8_000);
    }

    #[test]
    fn parallel_counts_match() {
        let lines = [
            "Fog and ships",
            "ships and gulls",
            "fog",
            "",
            "Gulls over fog",
        ];
        let counts = word_counts(&lines, 3);
        assert_eq!(counts["fog"], 3);
        assert_eq!(counts["gulls"], 2);
        assert_eq!(counts.values().sum::<usize>(), 10);
        assert_eq!(word_counts(&lines, 1), counts);
        assert!(word_counts(&[], 4).is_empty());
    }

    #[test]
    fn workers_keep_the_order() {
        let items: Vec<u64> = (0..100).collect();
        let squares = map_with_workers(items, 4, |n| n * n);
        assert_eq!(squares, (0..100).map(|n| n * n).collect::<Vec<u64>>());
        assert!(map_with_workers(Vec::<u64>::new(), 2, |n| n).is_empty());
    }

    #[test]
    fn transfers_keep_the_total() {
        let bank = Bank::new(&[1_000, 1_000, 1_000]);
        thread::scope(|s| {
            for t in 0..6 {
                let bank = &bank;
                s.spawn(move || {
                    for i in 0..1_000 {
                        let from = (t + i) % 3;
                        bank.transfer(from, (from + 1 + t % 2) % 3, 7);
                    }
                });
            }
        });
        assert_eq!(bank.total(), 3_000);
        assert!(!bank.transfer(0, 1, 1_000_000));
    }

    #[test]
    fn parallel_sort_sorts() {
        let mut state: u64 = 1;
        let mut values: Vec<u64> = (0..50_000)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1);
                state >> 40
            })
            .collect();
        let mut expected = values.clone();
        expected.sort();
        parallel_sort(&mut values);
        assert_eq!(values, expected);
    }
}
