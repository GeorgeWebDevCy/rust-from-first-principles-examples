fn numbers(descending: bool) -> impl Iterator<Item = u32> {
    if descending {
        (0..3).rev()
    } else {
        0..3
    }
}

fn main() {
    for n in numbers(true) {
        println!("{n}");
    }
}
