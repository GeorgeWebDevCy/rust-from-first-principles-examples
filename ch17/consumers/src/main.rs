//! Consumers: methods that run an iterator to the end, or until they have an answer.
use std::collections::{BTreeMap, HashSet};

fn main() {
    let scores = [72, 95, 58, 95, 81];

    // Numbers: `sum`, `count`, `min`, `max`. `sum` needs to know its result type.
    let total: i32 = scores.iter().sum();
    let passed = scores.iter().filter(|&&s| s >= 60).count();
    println!(
        "total {total}, passed {passed}, best {:?}",
        scores.iter().max()
    );

    // `fold` is the general form: a starting value and a step.
    let (lowest, highest) = scores
        .iter()
        .fold((i32::MAX, i32::MIN), |(lo, hi), &s| (lo.min(s), hi.max(s)));
    let sentence = ["fog", "over", "harbour"]
        .iter()
        .fold(String::new(), |acc, word| {
            if acc.is_empty() {
                word.to_string()
            } else {
                acc + " " + word
            }
        });
    println!("range {lowest}..={highest}, sentence = {sentence:?}");

    // Questions that stop early: `any`, `all`, `find`, `position`.
    println!(
        "any over 90? {}  all over 50? {}  first under 60: {:?}  where: {:?}",
        scores.iter().any(|&s| s > 90),
        scores.iter().all(|&s| s > 50),
        scores.iter().find(|&&s| s < 60),
        scores.iter().position(|&s| s < 60)
    );

    // Keys: `max_by_key`, `min_by_key`; with ties, `max_by_key` returns the last.
    let words = ["fog", "harbour", "ships", "lantern"];
    println!(
        "longest {:?}, shortest {:?}",
        words.iter().max_by_key(|w| w.len()),
        words.iter().min_by_key(|w| w.len())
    );

    // `collect` builds whatever collection the type asks for.
    let distinct: HashSet<i32> = scores.iter().copied().collect();
    let lengths: BTreeMap<&str, usize> = words.iter().map(|w| (*w, w.len())).collect();
    let initials: String = words.iter().map(|w| w.chars().next().unwrap()).collect();
    println!("{} distinct, {lengths:?}, {initials:?}", distinct.len());

    // Collecting `Result`s gives the first error, or all the values.
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("{good:?} {}", bad.unwrap_err());

    // `partition` splits in two; `unzip` turns pairs into two collections.
    let (high, low): (Vec<i32>, Vec<i32>) = scores.iter().partition(|&&s| s >= 80);
    let (names, sizes): (Vec<&str>, Vec<usize>) = words.iter().map(|w| (*w, w.len())).unzip();
    println!("high {high:?} low {low:?} | {names:?} {sizes:?}");
}
