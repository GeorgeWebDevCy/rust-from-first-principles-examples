//! What `.await` does: the `Future` trait, polling and waking, and a tiny executor.
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

/// A future that's ready after it has been polled `left + 1` times.
struct Countdown {
    left: u32,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        println!("  polled with {} left", self.left);
        if self.left == 0 {
            return Poll::Ready("lift-off");
        }
        self.left -= 1;
        // Not ready, but there's no reason to wait: ask to be polled again at once.
        cx.waker().wake_by_ref();
        Poll::Pending
    }
}

/// What a `Delay` and the thread that finishes it share.
#[derive(Default)]
struct Shared {
    done: bool,
    waker: Option<Waker>,
}

/// A future that's ready once a timer thread has slept for `duration`.
struct Delay {
    duration: Duration,
    shared: Option<Arc<Mutex<Shared>>>,
}

impl Future for Delay {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let duration = self.duration;
        let shared = self.shared.get_or_insert_with(|| {
            // First poll: start the timer.
            let shared = Arc::new(Mutex::new(Shared::default()));
            let timer = Arc::clone(&shared);
            thread::spawn(move || {
                thread::sleep(duration);
                let mut state = timer.lock().unwrap();
                state.done = true;
                if let Some(waker) = state.waker.take() {
                    waker.wake();
                }
            });
            shared
        });
        let mut state = shared.lock().unwrap();
        if state.done {
            Poll::Ready(())
        } else {
            // Leave a waker for the timer thread, then let the executor do other things.
            state.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// Wakes a thread that's parked, waiting for its future to make progress.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

/// Runs one future to completion on the current thread: an executor in ten lines.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut polls = 0;
    loop {
        polls += 1;
        if let Poll::Ready(value) = future.as_mut().poll(&mut cx) {
            println!("  ready after {polls} polls");
            return value;
        }
        // Sleep until a waker calls `unpark`. (A spurious wake-up just polls again.)
        thread::park();
    }
}

fn main() {
    println!("a hand-written future:");
    println!("{}", block_on(Countdown { left: 2 }));

    println!("an async block awaiting it, then an async fn:");
    let answer = block_on(async {
        let first = Countdown { left: 1 }.await;
        let second = add(40, 2).await;
        format!("{first}, {second}")
    });
    println!("{answer}");

    println!("a future woken by another thread:");
    block_on(Delay {
        duration: Duration::from_millis(50),
        shared: None,
    });
    println!("the delay is over");
}

async fn add(a: u32, b: u32) -> u32 {
    a + b
}
