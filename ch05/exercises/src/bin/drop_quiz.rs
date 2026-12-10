//! Exercise 3: predict the output, then run it.
/// A string literal has the type `&'static str`; Chapter 7 explains `'static`.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn pass_through(item: Noisy) -> Noisy {
    println!("pass_through has {}", item.0);
    item
}

fn main() {
    let first = Noisy("first");
    let second = pass_through(Noisy("second"));
    let third = Noisy("third");
    drop(first);
    let _fourth = Noisy("fourth");
    let moved = third;
    println!("end of main");
    let _ = second.0;
    let _keep = moved;
}
