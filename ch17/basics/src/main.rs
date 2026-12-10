//! The `Iterator` trait, what a `for` loop does, and the three ways to iterate
//! over a collection.

fn main() {
    // An iterator hands out one item per call to `next`, then `None`.
    let words = vec!["fog", "over", "harbour"];
    let mut it = words.iter();
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());
    println!("{:?}", it.next());

    // A `for` loop calls `into_iter` on what it's given, then `next` until `None`.
    spelled_out_for(&words);

    // Three ways to iterate over a vector.
    let mut scores = vec![3, 18, 7];
    for score in scores.iter() {
        // `&i32`: borrowed
        print!("{score} ");
    }
    for score in scores.iter_mut() {
        // `&mut i32`: borrowed mutably
        *score *= 10;
    }
    for score in scores {
        // `i32`: the vector is consumed
        print!("{score} ");
    }
    println!();
    // `scores` has been moved into the last loop and can't be used here.

    // `&v` and `&mut v` in a `for` loop mean `v.iter()` and `v.iter_mut()`.
    let names = vec![String::from("Ada"), String::from("Grace")];
    for name in &names {
        print!("{} ", name.len());
    }
    println!("still have {} names", names.len());

    // Adapters are lazy: nothing runs until something asks for items.
    let numbers = [1, 2, 3];
    let doubled = numbers.iter().map(|n| {
        println!("  doubling {n}");
        n * 2
    });
    println!("adapter created, nothing doubled yet");
    let total: i32 = doubled.sum();
    println!("total = {total}");

    // Ranges are iterators too, and can be endless.
    let first_squares_over_50 = (1..).map(|n| n * n).find(|&square| square > 50);
    println!("{first_squares_over_50:?}");
}

/// What `for word in words { print!("{word} ") }` does, written out.
#[allow(clippy::while_let_on_iterator)] // Clippy would rightly suggest `for`
fn spelled_out_for(words: &[&str]) {
    let mut it = IntoIterator::into_iter(words);
    while let Some(word) = it.next() {
        print!("{word} ");
    }
    println!();
}
