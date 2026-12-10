fn main() {
    let s = String::from("maybe");
    let keep = std::env::args().count() > 5;
    if keep {
        let _kept = s;
    }
    println!("{s}");
}
