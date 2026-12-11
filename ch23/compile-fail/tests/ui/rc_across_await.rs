// A task may move between threads at an `.await`, so it can't hold an `Rc` across one.
use std::rc::Rc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let handle = tokio::spawn(async {
        let shared = Rc::new(5);
        tokio::time::sleep(Duration::from_millis(10)).await;
        println!("{shared}");
    });
    handle.await.unwrap();
}
