fn main() {
    let a = String::from("lighthouse");
    let b = String::from("fog");
    let result = longest(&a, &b);
    println!("longest: {result}");

    let first = first_word("keeper of the light");
    println!("first word: {first}");

    let kept = keep_first(&a, &String::from("temporary"));
    println!("kept: {kept}");

    println!("{}", describe(&b));
}

fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

fn first_word(text: &str) -> &str {
    text.split_whitespace().next().unwrap_or("")
}

fn keep_first<'a>(x: &'a str, _y: &str) -> &'a str {
    x
}

fn describe(text: &str) -> String {
    format!("{text} has {} bytes", text.len())
}
