fn announce(text: String) {
    println!("{text}");
}

fn main() {
    let line = String::from("ahoy");
    for _ in 0..2 {
        announce(line);
    }
}
