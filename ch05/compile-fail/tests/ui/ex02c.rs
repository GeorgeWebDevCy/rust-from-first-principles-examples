fn main() {
    let names = vec![String::from("Ada"), String::from("Grace")];
    for name in names {
        println!("hello {name}");
    }
    println!("{} names", names.len());
}
