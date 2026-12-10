// Iterating borrows the map, so the loop can't insert into it.
use std::collections::HashMap;

fn main() {
    let mut counts: HashMap<String, u32> = HashMap::from([(String::from("fog"), 2)]);
    for (word, count) in &counts {
        if *count > 1 {
            counts.insert(format!("{word}s"), 1);
        }
    }
}
