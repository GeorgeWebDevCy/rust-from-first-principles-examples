fn main() {
    let maybe: Option<i32> = Some(3);
    let Some(value) = maybe;
    println!("{value}");
}
