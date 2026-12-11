//! Spreading work over threads, keeping results in order.
use std::num::NonZero;
use std::panic;
use std::thread;

/// The number of threads to use by default: as many as the system can run at once.
pub fn default_jobs() -> usize {
    thread::available_parallelism().map_or(1, NonZero::get)
}

/// Applies `f` to every item on up to `jobs` threads, returning the results in the
/// order of `items`.
///
/// The items are split into `jobs` runs of nearly equal length, one per thread, and
/// each thread maps its run in order. With one job, or one item, no thread is started.
/// If `f` panics, the panic is passed on to the caller once every thread has finished.
///
/// ```
/// use lumen_core::parallel::parallel_map;
///
/// let lengths = parallel_map(vec!["fog", "harbour", "ships"], 2, |word| word.len());
/// assert_eq!(lengths, [3, 7, 5]);
/// ```
pub fn parallel_map<I, O, F>(items: Vec<I>, jobs: usize, f: F) -> Vec<O>
where
    I: Send,
    O: Send,
    F: Fn(I) -> O + Sync,
{
    if jobs <= 1 || items.len() <= 1 {
        return items.into_iter().map(f).collect();
    }
    let size = items.len().div_ceil(jobs);
    let mut runs: Vec<Vec<I>> = Vec::new();
    let mut items = items.into_iter().peekable();
    while items.peek().is_some() {
        runs.push(items.by_ref().take(size).collect());
    }
    // Every thread borrows the same `f`, which is why it must be `Sync`.
    let f = &f;
    thread::scope(|s| {
        let handles: Vec<_> = runs
            .into_iter()
            .map(|run| s.spawn(move || run.into_iter().map(f).collect::<Vec<O>>()))
            .collect();
        handles
            .into_iter()
            .flat_map(|handle| {
                handle
                    .join()
                    .unwrap_or_else(|payload| panic::resume_unwind(payload))
            })
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_their_order_for_any_number_of_jobs() {
        let items: Vec<usize> = (0..103).collect();
        let expected: Vec<usize> = items.iter().map(|n| n * 2).collect();
        for jobs in [0, 1, 2, 7, 103, 500] {
            assert_eq!(
                parallel_map(items.clone(), jobs, |n| n * 2),
                expected,
                "{jobs}"
            );
        }
        assert!(parallel_map(Vec::<u8>::new(), 4, |n| n).is_empty());
    }

    #[test]
    fn work_really_is_shared_between_threads() {
        let ids = parallel_map((0..4).collect(), 4, |_: i32| thread::current().id());
        assert!(ids.iter().any(|id| *id != ids[0]));
    }

    #[test]
    #[should_panic(expected = "item 5 is bad")]
    fn panics_reach_the_caller() {
        parallel_map((0..10).collect(), 3, |n: i32| {
            assert!(n != 5, "item {n} is bad");
            n
        });
    }
}
