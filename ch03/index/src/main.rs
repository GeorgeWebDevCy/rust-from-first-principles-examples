use std::env;

fn main() {
    let days = ["Mon", "Tue", "Wed", "Thu", "Fri"];
    let i: usize = env::args()
        .nth(1)
        .expect("usage: index <number>")
        .parse()
        .expect("a whole number");
    println!("get({i}) = {:?}", days.get(i));
    println!("days[{i}] = {}", days[i]);
}
