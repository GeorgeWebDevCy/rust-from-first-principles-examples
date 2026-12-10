// `f64` is `PartialEq` but not `Eq` (NaN != NaN), so neither is a struct holding one.
#[derive(PartialEq, Eq)]
struct Reading {
    sensor: u32,
    value: f64,
}

fn main() {
    let a = Reading { sensor: 1, value: 2.5 };
    println!("{}", a == a);
}
