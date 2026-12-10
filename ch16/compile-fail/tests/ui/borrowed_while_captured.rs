// A closure that changes `count` holds a mutable borrow of it for as long as
// the closure is still going to be used.
fn main() {
    let mut count = 0;
    let mut tick = || count += 1;
    println!("{count}");
    tick();
}
