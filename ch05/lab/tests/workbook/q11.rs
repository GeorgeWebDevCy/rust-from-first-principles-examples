fn main() {
    let s = String::from("twin");
    let v = vec![s, s.clone()];
    println!("{v:?}");
}
