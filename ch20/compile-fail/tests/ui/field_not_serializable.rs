// Deriving `Serialize` needs every field's type to implement it.
use serde::Serialize;
use std::time::Instant;

#[derive(Serialize)]
struct Session {
    user: String,
    started: Instant,
}

fn main() {}
