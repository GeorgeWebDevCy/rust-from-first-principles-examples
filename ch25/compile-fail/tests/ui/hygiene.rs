// A variable a macro makes up can't be seen by the code that called it.
macro_rules! make_total {
    ($a:expr, $b:expr) => {
        let total = $a + $b;
    };
}

fn main() {
    make_total!(2, 3);
    println!("{total}");
}
