fn first_char(text: &str) -> char {
    let Some(c) = text.chars().next() else {
        println!("empty text");
    };
    c
}

fn main() {
    println!("{}", first_char("fog"));
}
