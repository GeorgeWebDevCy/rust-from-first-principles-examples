// This closure gives away the string it captured, so it can only run once.
fn main() {
    let name = String::from("lumen");
    let give_back = move || name;
    let first = give_back();
    let second = give_back();
    println!("{first} {second}");
}
