// A standard `MutexGuard` can't move to another thread, so a spawned task can't hold one
// across an `.await`.
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[tokio::main]
async fn main() {
    let total = Arc::new(Mutex::new(0));
    let shared = Arc::clone(&total);
    let handle = tokio::spawn(async move {
        let mut guard = shared.lock().unwrap();
        tokio::time::sleep(Duration::from_millis(10)).await;
        *guard += 1;
    });
    handle.await.unwrap();
    println!("{}", total.lock().unwrap());
}
