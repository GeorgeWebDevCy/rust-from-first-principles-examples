fn main() {
    let a = [String::from("x"), String::from("y")];
    let b = a;
    println!("{} {}", a.len(), b.len());
}
