fn shout(text: String) {
    println!("{}!", text.to_uppercase());
}

fn main() {
    let name = String::from("Ada");
    shout(name);
    println!("{name}");
}
