// Every closure has its own type, even when two look identical.
fn main() {
    let n = 2;
    let pick_first = std::env::args().count() > 5;
    let f = if pick_first { move |x: i32| x + n } else { move |x: i32| x * n };
    println!("{}", f(10));
}
