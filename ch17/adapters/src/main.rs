//! Adapters: iterators built from other iterators.

fn main() {
    let words = ["fog", "over", "the", "harbour", "and", "the", "ships"];

    // `map` transforms each item; `filter` keeps some of them.
    let long: Vec<String> = words
        .iter()
        .filter(|word| word.len() > 3)
        .map(|word| word.to_uppercase())
        .collect();
    println!("long, shouted: {long:?}");

    // `enumerate` numbers the items; `skip` and `take` cut the sequence.
    for (i, word) in words.iter().enumerate().skip(2).take(3) {
        print!("{i}:{word} ");
    }
    println!();

    // `zip` walks two iterators in step, stopping at the shorter.
    let prices = [4.5, 12.0, 3.25];
    let items = ["rope", "lamp", "map", "flag"];
    for (item, price) in items.iter().zip(prices) {
        print!("{item}={price} ");
    }
    println!();

    // `chain` joins two iterators; `rev` runs backwards.
    let both: Vec<i32> = (1..=3).chain(7..=8).rev().collect();
    println!("chain, rev: {both:?}");

    // `filter_map` filters and maps in one step: here, keeping what parses.
    let inputs = ["42", "x", "7", "", "-3"];
    let numbers: Vec<i32> = inputs.iter().filter_map(|s| s.parse().ok()).collect();
    println!("parsed: {numbers:?}");

    // `flat_map` maps each item to an iterator, and flattens the results.
    let lines = ["fog over", "the harbour", ""];
    let all_words: Vec<&str> = lines
        .iter()
        .flat_map(|line| line.split_whitespace())
        .collect();
    println!("words: {all_words:?}");

    // `take_while` and `skip_while` stop or start at the first item that fails.
    let readings = [2, 4, 9, 3, 12, 1];
    let rising: Vec<i32> = readings.iter().copied().take_while(|&r| r < 9).collect();
    let rest: Vec<i32> = readings.iter().copied().skip_while(|&r| r < 9).collect();
    println!("take_while: {rising:?}  skip_while: {rest:?}");

    // `step_by` takes every nth item; `windows` (a slice method) overlapping runs.
    let evens: Vec<i32> = (0..10).step_by(2).collect();
    let rises: Vec<i32> = readings.windows(2).map(|pair| pair[1] - pair[0]).collect();
    println!("step_by: {evens:?}  differences: {rises:?}");

    // `peekable` lets you look at the next item without taking it.
    let mut letters = "aaabccdddd".chars().peekable();
    let mut runs = Vec::new();
    while let Some(c) = letters.next() {
        let mut count = 1;
        while letters.peek() == Some(&c) {
            letters.next();
            count += 1;
        }
        runs.push(format!("{c}{count}"));
    }
    println!("runs: {}", runs.join(" "));
}
