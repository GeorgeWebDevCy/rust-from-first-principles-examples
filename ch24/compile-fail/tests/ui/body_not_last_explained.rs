// The same mistake, with `debug_handler` asking the compiler for a clearer message.
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};

#[axum::debug_handler]
async fn add(Json(title): Json<String>, State(count): State<u32>) -> String {
    format!("{title} {count}")
}

fn main() {
    let _app: Router = Router::new().route("/", post(add)).with_state(5u32);
}
