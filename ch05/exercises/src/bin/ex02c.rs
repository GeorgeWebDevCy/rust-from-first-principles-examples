fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    let count = names.len();
    for name in names {
        println!("hello {name}");
    }
    println!("{count} names");
}
