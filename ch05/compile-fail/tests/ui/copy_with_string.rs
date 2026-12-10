#[derive(Clone, Copy)]
struct Label {
    text: String,
}

fn main() {
    let label = Label {
        text: String::from("north"),
    };
    let copy = label;
    println!("{} {}", label.text, copy.text);
}
