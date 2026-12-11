// Handlers run as tasks on any thread, so they can't hold an `Rc` across an `.await`.
use std::rc::Rc;
use std::time::Duration;

use axum::routing::get;
use axum::Router;

#[axum::debug_handler]
async fn slow() -> String {
    let title = Rc::new(String::from("The Lighthouse"));
    tokio::time::sleep(Duration::from_millis(10)).await;
    title.to_string()
}

fn main() {
    let _app: Router = Router::new().route("/", get(slow));
}
