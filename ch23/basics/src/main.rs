//! `async fn`, `.await`, and running futures with tokio.
use std::time::{Duration, Instant};

use tokio::time::sleep;

/// Waits, then answers: a stand-in for a request to a slow server.
async fn fetch(name: &str, millis: u64) -> String {
    sleep(Duration::from_millis(millis)).await;
    format!("{name} after {millis} ms")
}

#[tokio::main]
async fn main() {
    // Calling an async fn runs nothing yet: it returns a future.
    let future = fetch("harbour", 10);
    println!("the future exists, but nothing has run");
    println!("{}", future.await);

    // One after another, the waits add up.
    let start = Instant::now();
    let a = fetch("a", 150).await;
    let b = fetch("b", 150).await;
    let took = start.elapsed();
    println!("in turn: {a}, {b}");
    println!("  at least 300 ms: {}", took >= Duration::from_millis(300));

    // `join!` runs both at once on this task, so the waits overlap.
    let start = Instant::now();
    let (a, b) = tokio::join!(fetch("a", 150), fetch("b", 150));
    let took = start.elapsed();
    println!("together: {a}, {b}");
    println!("  under 300 ms: {}", took < Duration::from_millis(300));

    // `spawn` starts a task, which the runtime runs alongside the others.
    let mut handles = Vec::new();
    for i in 1..=3 {
        handles.push(tokio::spawn(async move {
            fetch(&format!("task {i}"), 10 * i).await
        }));
    }
    for handle in handles {
        println!("{}", handle.await.unwrap());
    }

    // Tasks are cheap: ten thousand of them, all waiting at once.
    let start = Instant::now();
    let mut tasks = Vec::new();
    for i in 0..10_000u64 {
        tasks.push(tokio::spawn(async move {
            sleep(Duration::from_millis(100)).await;
            i
        }));
    }
    let mut sum = 0;
    for task in tasks {
        sum += task.await.unwrap();
    }
    println!("10,000 tasks slept 100 ms each, sum {sum}");
    println!(
        "  in well under a second: {}",
        start.elapsed() < Duration::from_secs(1)
    );
}
