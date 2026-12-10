fn find_index(words: &[&str], target: &str) -> Option<usize> {
    for (i, word) in words.iter().enumerate() {
        if *word == target {
            return Some(i);
        }
    }
    None
}

fn second_word_length(text: &str) -> Option<usize> {
    let second = text.split_whitespace().nth(1)?;
    Some(second.len())
}

fn main() {
    let words = ["fog", "ships", "gulls"];
    let found = find_index(&words, "ships");
    let missing = find_index(&words, "whale");

    match found {
        Some(i) => println!("ships is at {i}"),
        None => println!("no ships"),
    }
    if let Some(i) = missing {
        println!("whale is at {i}");
    } else {
        println!("no whale");
    }

    println!("{} {}", missing.unwrap_or(99), found.is_some());
    println!("{:?} {:?}", found.map(|i| i * 10), missing.map(|i| i * 10));
    println!(
        "{:?}",
        found
            .and_then(|i| words.get(i + 1))
            .map(|w| w.to_uppercase())
    );
    println!("{:?}", missing.ok_or("not found"));

    println!(
        "{:?} {:?}",
        second_word_length("the keeper"),
        second_word_length("alone")
    );
}
