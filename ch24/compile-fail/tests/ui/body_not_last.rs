// The request body can be read only once, so the extractor that reads it must be last.
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};

async fn add(Json(title): Json<String>, State(count): State<u32>) -> String {
    format!("{title} {count}")
}

fn main() {
    let _app: Router = Router::new().route("/", post(add)).with_state(5u32);
}
