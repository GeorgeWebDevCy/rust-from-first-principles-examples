//! Coordinating tasks: timeouts, racing with `select!`, cancellation, channels and
//! limits on how many run at once.
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::sync::{Semaphore, mpsc, oneshot};
use tokio::time::{sleep, timeout};

async fn fetch(name: &str, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("{name} after {millis} ms")
}

/// Prints when it's dropped, to show when a future is cancelled.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("  dropped {}", self.0);
    }
}

/// A request to the counter task, with a channel for its answer.
enum Request {
    Add(u64),
    Total(oneshot::Sender<u64>),
}

#[tokio::main]
async fn main() {
    // A timeout wraps any future.
    match timeout(Duration::from_millis(50), fetch("slow", 500)).await {
        Ok(answer) => println!("{answer}"),
        Err(_) => println!("gave up after 50 ms"),
    }

    // `select!` waits for whichever finishes first, and drops the others.
    tokio::select! {
        answer = fetch("fast", 20) => println!("first: {answer}"),
        answer = async {
            let _guard = Noisy("the slow branch");
            fetch("slow", 500).await
        } => println!("first: {answer}"),
    }

    // A task that owns its state, and answers requests sent over a channel.
    let (requests, mut inbox) = mpsc::channel::<Request>(16);
    let counter = tokio::spawn(async move {
        let mut total = 0;
        while let Some(request) = inbox.recv().await {
            match request {
                Request::Add(n) => total += n,
                Request::Total(reply) => {
                    let _ = reply.send(total);
                }
            }
        }
    });
    for n in [5, 10, 27] {
        requests.send(Request::Add(n)).await.unwrap();
    }
    let (reply, answer) = oneshot::channel();
    requests.send(Request::Total(reply)).await.unwrap();
    println!("total: {}", answer.await.unwrap());
    drop(requests);
    counter.await.unwrap();

    // A semaphore lets at most two of the ten tasks work at once.
    let permits = Arc::new(Semaphore::new(2));
    let running = Arc::new(AtomicUsize::new(0));
    let most = Arc::new(AtomicUsize::new(0));
    let mut tasks = Vec::new();
    for _ in 0..10 {
        let (permits, running, most) = (permits.clone(), running.clone(), most.clone());
        tasks.push(tokio::spawn(async move {
            let _permit = permits.acquire().await.unwrap();
            let now = running.fetch_add(1, Ordering::SeqCst) + 1;
            most.fetch_max(now, Ordering::SeqCst);
            sleep(Duration::from_millis(10)).await;
            running.fetch_sub(1, Ordering::SeqCst);
        }));
    }
    for task in tasks {
        task.await.unwrap();
    }
    println!("at most {} ran at once", most.load(Ordering::SeqCst));
}
