// A handler must return something axum can turn into a response.
use axum::routing::get;
use axum::Router;

struct Book {
    title: String,
}

#[axum::debug_handler]
async fn first() -> Book {
    Book {
        title: String::from("The Lighthouse"),
    }
}

fn main() {
    let _app: Router = Router::new().route("/", get(first));
}
