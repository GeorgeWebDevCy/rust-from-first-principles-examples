// A `Secret` has no `Display`, so it can't be printed by accident: not in a
// message, a log line or an error.
use ch33_config::Secret;

fn main() {
    let key = Secret::new("sk-not-real");
    println!("using key {key}");
}
