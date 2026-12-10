fn main() {
    let n: u8 = 7;
    let size = match n {
        0 => "zero",
        1..=9 => "small",
    };
    println!("{size}");
}
