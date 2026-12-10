fn main() {
    let words = ["fog", "ships"];
    let position = words.iter().position(|w| *w == "ships");
    let next = position + 1;
    println!("{next}");
}
