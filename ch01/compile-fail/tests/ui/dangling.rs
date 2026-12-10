fn main() {
    let first;
    {
        let name = String::from("Ada");
        first = &name;
    }
    println!("The first name was {first}");
}
