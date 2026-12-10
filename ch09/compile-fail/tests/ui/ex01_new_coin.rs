enum Coin {
    Cent,
    Nickel,
    Dime,
    Quarter,
    HalfDollar,
}

fn cents(coin: Coin) -> u32 {
    match coin {
        Coin::Cent => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter => 25,
    }
}

fn main() {
    println!("{}", cents(Coin::HalfDollar));
}
