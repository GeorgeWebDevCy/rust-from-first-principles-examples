// `push_str` borrows the text it appends; it doesn't take a `String`.
fn main() {
    let mut line = String::from("fog");
    let more = String::from(" lifts");
    line.push_str(more);
    println!("{line}");
}
