fn main() {
    let mut words = vec![
        String::from("Fog"),
        String::from("Ships"),
        String::from("Waves"),
    ];

    for word in &words {
        print!("{word} ");
    }
    println!("({} words)", words.len());

    for word in &mut words {
        word.make_ascii_lowercase();
    }
    println!("{words:?}");

    let mut extra = Vec::new();
    for word in &words {
        if word.len() > 3 {
            extra.push(format!("{word}!"));
        }
    }
    words.extend(extra);
    println!("{words:?}");

    words.retain(|word| !word.ends_with('!'));
    for (i, word) in words.iter_mut().enumerate() {
        word.insert_str(0, &format!("{}. ", i + 1));
    }
    println!("{words:?}");
}
