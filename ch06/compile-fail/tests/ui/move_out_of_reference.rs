fn take_first(words: &[String]) -> String {
    let first = &words[0];
    *first
}

fn main() {
    let words = vec![String::from("fog")];
    println!("{}", take_first(&words));
}
