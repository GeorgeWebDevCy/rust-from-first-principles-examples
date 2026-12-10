struct Excerpt<'a> {
    text: &'a str,
}

fn main() {
    let excerpt;
    {
        let poem = String::from("The fog comes in.");
        excerpt = Excerpt { text: &poem };
    }
    println!("{}", excerpt.text);
}
