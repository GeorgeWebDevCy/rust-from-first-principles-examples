// A string can't be indexed by a number: which byte, or which character?
fn main() {
    let word = String::from("naïve");
    let first = word[0];
    println!("{first}");
}
