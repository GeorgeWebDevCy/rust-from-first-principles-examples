// A macro that expands to itself never finishes expanding.
macro_rules! again {
    ($x:expr) => {
        again!($x + 1)
    };
}

fn main() {
    let n = again!(0);
    println!("{n}");
}
