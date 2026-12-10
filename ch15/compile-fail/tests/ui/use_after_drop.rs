// `drop(x)` takes ownership: `x` can't be used afterwards.
fn main() {
    let name = String::from("lumen");
    drop(name);
    println!("{name}");
}
