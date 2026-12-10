// Two mutable borrows of the same map at once.
use std::collections::HashMap;

fn main() {
    let mut balances: HashMap<&str, i64> = HashMap::from([("ada", 50), ("grace", 20)]);
    let from = balances.get_mut("ada").unwrap();
    let to = balances.get_mut("grace").unwrap();
    *from -= 10;
    *to += 10;
}
