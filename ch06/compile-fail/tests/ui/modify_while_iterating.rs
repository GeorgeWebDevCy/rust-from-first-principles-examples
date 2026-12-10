fn main() {
    let mut words = vec![String::from("fog"), String::from("ships")];
    for word in &words {
        if word.len() > 3 {
            words.push(format!("{word}!"));
        }
    }
    println!("{words:?}");
}
