//! `impl Trait` in return position, and when a trait object is needed instead.
use std::fmt::Display;

/// The real return type is `StepBy<Range<u32>>`, but callers only need to know it's
/// an iterator of `u32`s.
fn evens(limit: u32) -> impl Iterator<Item = u32> {
    (0..limit).step_by(2)
}

/// A longer chain, with a type nobody wants to write out:
/// `Chain<Rev<RangeInclusive<u32>>, Once<u32>>`.
fn countdown(from: u32) -> impl Iterator<Item = u32> {
    (1..=from).rev().chain(std::iter::once(0))
}

/// Returns one concrete type, chosen by the function, not the caller.
fn greeting(name: &str) -> impl Display {
    format!("Hello, {name}!")
}

/// Two different types can't hide behind one `impl Trait`, so this function
/// returns a boxed trait object instead.
fn numbers(descending: bool) -> Box<dyn Iterator<Item = u32>> {
    if descending {
        Box::new(countdown(3))
    } else {
        Box::new(evens(7))
    }
}

/// With a generic, the caller chooses the type. With `impl Trait` in return
/// position, the function chooses it.
fn show_all<T: Display>(items: &[T]) -> String {
    let mut out = Vec::new();
    for item in items {
        out.push(item.to_string());
    }
    out.join(" ")
}

fn main() {
    let evens: Vec<u32> = evens(10).collect();
    println!("evens: {evens:?}");
    let countdown: Vec<u32> = countdown(3).collect();
    println!("countdown: {countdown:?}");
    println!("{}", greeting("Lumen"));

    for descending in [false, true] {
        let all: Vec<u32> = numbers(descending).collect();
        println!("numbers({descending}): {all:?}");
    }

    println!("{}", show_all(&[1.5, 2.25]));
    println!("{}", show_all(&["fog", "ships"]));
}
