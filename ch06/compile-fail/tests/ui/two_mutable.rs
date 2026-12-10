fn main() {
    let mut text = String::from("fog");
    let a = &mut text;
    let b = &mut text;
    a.push('!');
    b.push('?');
    println!("{text}");
}
