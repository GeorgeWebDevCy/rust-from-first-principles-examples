//! Chapter 23 exercises: solutions, checked by the tests at the bottom.
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinSet;
use tokio::time::sleep;

// Exercise 1: fetching everything at once.

/// A stand-in for a slow request: waits 10 ms per character of `name`.
pub async fn fetch(name: String) -> String {
    sleep(Duration::from_millis(10 * name.len() as u64)).await;
    name.to_uppercase()
}

/// Fetches every name at once, returning the answers in the order of `names`.
pub async fn fetch_all(names: Vec<String>) -> Vec<String> {
    let mut set = JoinSet::new();
    for (i, name) in names.into_iter().enumerate() {
        set.spawn(async move { (i, fetch(name).await) });
    }
    let mut answers = Vec::new();
    while let Some(result) = set.join_next().await {
        answers.push(result.expect("fetch doesn't panic"));
    }
    answers.sort_by_key(|&(i, _)| i);
    answers.into_iter().map(|(_, answer)| answer).collect()
}

// Exercise 2: retrying.

/// Calls `attempt` until it succeeds, at most `tries` times, waiting `delay` after
/// the first failure and twice as long after each one after that. Returns the last
/// error if every try fails.
pub async fn retry<T, E, F, Fut>(tries: u32, mut delay: Duration, mut attempt: F) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let mut tries_left = tries.max(1);
    loop {
        match attempt().await {
            Ok(value) => return Ok(value),
            Err(error) if tries_left == 1 => return Err(error),
            Err(_) => {
                tries_left -= 1;
                sleep(delay).await;
                delay *= 2;
            }
        }
    }
}

// Exercise 3: giving way.

/// A future that's pending the first time it's polled and ready the second, letting
/// other tasks run in between.
#[derive(Default)]
pub struct YieldNow {
    yielded: bool,
}

impl Future for YieldNow {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.yielded {
            return Poll::Ready(());
        }
        self.yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

// Exercise 4: the first success.

/// Runs both futures at once and returns the first `Ok`. If one fails, waits for the
/// other; if both fail, returns both errors.
pub async fn first_ok<T, E>(
    a: impl Future<Output = Result<T, E>>,
    b: impl Future<Output = Result<T, E>>,
) -> Result<T, (E, E)> {
    tokio::pin!(a, b);
    tokio::select! {
        result = &mut a => match result {
            Ok(value) => Ok(value),
            Err(first) => b.await.map_err(|second| (first, second)),
        },
        result = &mut b => match result {
            Ok(value) => Ok(value),
            Err(second) => a.await.map_err(|first| (first, second)),
        },
    }
}

// Exercise 5: a bounded pipeline.

/// Sends `numbers` through a channel that holds at most `capacity` of them, to a task
/// that squares and sums them. Returns the sum.
pub async fn sum_of_squares(numbers: Vec<u64>, capacity: usize) -> u64 {
    let (sender, mut receiver) = mpsc::channel(capacity.max(1));
    let consumer = tokio::spawn(async move {
        let mut total = 0;
        while let Some(n) = receiver.recv().await {
            total += n * n;
        }
        total
    });
    for n in numbers {
        // Waits while the channel is full.
        sender.send(n).await.expect("the consumer is running");
    }
    drop(sender);
    consumer.await.expect("the consumer doesn't panic")
}

// Exercise 6: an actor.

enum Message {
    Add(String),
    Count(String, oneshot::Sender<usize>),
}

/// A handle to a task that counts words. Handles can be cloned and used from any
/// task; the counting task stops when the last handle is dropped.
#[derive(Clone)]
pub struct WordCounter {
    sender: mpsc::Sender<Message>,
}

impl WordCounter {
    /// Starts the counting task. Must be called inside a tokio runtime.
    pub fn start() -> WordCounter {
        let (sender, mut inbox) = mpsc::channel(32);
        tokio::spawn(async move {
            let mut counts = std::collections::HashMap::new();
            while let Some(message) = inbox.recv().await {
                match message {
                    Message::Add(text) => {
                        for word in text.split_whitespace() {
                            *counts.entry(word.to_lowercase()).or_insert(0) += 1;
                        }
                    }
                    Message::Count(word, reply) => {
                        let _ = reply.send(counts.get(&word).copied().unwrap_or(0));
                    }
                }
            }
        });
        WordCounter { sender }
    }

    pub async fn add(&self, text: &str) {
        let message = Message::Add(text.to_string());
        self.sender
            .send(message)
            .await
            .expect("the counter is running");
    }

    pub async fn count(&self, word: &str) -> usize {
        let (reply, answer) = oneshot::channel();
        let message = Message::Count(word.to_lowercase(), reply);
        self.sender
            .send(message)
            .await
            .expect("the counter is running");
        answer.await.expect("the counter replies")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::time::Instant;

    #[tokio::test]
    async fn fetches_overlap_and_keep_their_order() {
        let names: Vec<String> = ["harbour", "fog", "lighthouse"].map(String::from).to_vec();
        let start = Instant::now();
        let answers = fetch_all(names).await;
        assert_eq!(answers, ["HARBOUR", "FOG", "LIGHTHOUSE"]);
        // One after another would take 200 ms; at once, about 100.
        assert!(start.elapsed() < Duration::from_millis(190));
    }

    #[tokio::test]
    async fn retries_until_success_or_give_up() {
        let calls = Cell::new(0);
        let result: Result<u32, &str> = retry(5, Duration::from_millis(1), || {
            calls.set(calls.get() + 1);
            let n = calls.get();
            async move { if n < 3 { Err("not yet") } else { Ok(n) } }
        })
        .await;
        assert_eq!(result, Ok(3));
        let result: Result<u32, &str> =
            retry(2, Duration::from_millis(1), || async { Err("never") }).await;
        assert_eq!(result, Err("never"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn yielding_lets_another_task_run() {
        let flag = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let setter = flag.clone();
        let task = tokio::spawn(async move {
            setter.store(true, std::sync::atomic::Ordering::SeqCst);
        });
        // On a one-thread runtime the spawned task can only run while this one waits.
        assert!(!flag.load(std::sync::atomic::Ordering::SeqCst));
        YieldNow::default().await;
        assert!(flag.load(std::sync::atomic::Ordering::SeqCst));
        task.await.unwrap();
    }

    async fn after(millis: u64, result: Result<u32, &'static str>) -> Result<u32, &'static str> {
        sleep(Duration::from_millis(millis)).await;
        result
    }

    #[tokio::test]
    async fn the_first_success_wins() {
        assert_eq!(first_ok(after(30, Ok(1)), after(10, Ok(2))).await, Ok(2));
        assert_eq!(first_ok(after(10, Err("a")), after(30, Ok(2))).await, Ok(2));
        assert_eq!(
            first_ok(after(10, Err("a")), after(20, Err("b"))).await,
            Err(("a", "b"))
        );
    }

    #[tokio::test]
    async fn the_pipeline_sums_everything() {
        let numbers: Vec<u64> = (1..=100).collect();
        assert_eq!(sum_of_squares(numbers.clone(), 4).await, 338_350);
        assert_eq!(sum_of_squares(numbers, 0).await, 338_350);
    }

    #[tokio::test]
    async fn the_actor_counts_from_many_tasks() {
        let counter = WordCounter::start();
        let mut tasks = Vec::new();
        for _ in 0..10 {
            let counter = counter.clone();
            tasks.push(tokio::spawn(
                async move { counter.add("Fog and fog").await },
            ));
        }
        for task in tasks {
            task.await.unwrap();
        }
        assert_eq!(counter.count("FOG").await, 20);
        assert_eq!(counter.count("ships").await, 0);
    }
}
