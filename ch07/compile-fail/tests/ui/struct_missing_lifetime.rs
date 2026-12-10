struct Excerpt {
    text: &str,
}

fn main() {
    let excerpt = Excerpt { text: "fog" };
    println!("{}", excerpt.text);
}
