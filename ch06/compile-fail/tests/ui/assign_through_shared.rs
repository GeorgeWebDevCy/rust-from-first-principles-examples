fn reset(count: &i32) {
    *count = 0;
}

fn main() {
    let count = 5;
    reset(&count);
    println!("{count}");
}
