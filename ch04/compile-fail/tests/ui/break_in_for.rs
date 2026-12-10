fn main() {
    let first_even = for n in 1..10 {
        if n % 2 == 0 {
            break n;
        }
    };
    println!("{first_even:?}");
}
