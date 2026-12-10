fn is_even(n: i64) -> bool {
    n % 2 == 0
}

fn main() {
    for n in [-3, 0, 7, 10] {
        println!("{n} is even: {}", is_even(n));
    }
}
