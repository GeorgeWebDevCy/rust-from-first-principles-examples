// Adapters are lazy: this `map` never runs. It's a warning by default; this
// file makes it an error to show it.
#![deny(unused_must_use)]

fn main() {
    let mut log = Vec::new();
    let ids = [1, 2, 3];
    ids.iter().map(|id| {
        log.push(*id);
        id * 2
    });
    println!("{log:?}");
}
