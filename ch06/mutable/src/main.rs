fn main() {
    let mut count = 0;
    increment(&mut count);
    increment(&mut count);
    println!("count = {count}");

    let mut scores = vec![70, 85, 92];
    add_bonus(&mut scores, 5);
    println!("{scores:?}");

    let mut text = String::from("light");
    let r = &mut text;
    r.push_str("house");
    text.push('!');
    println!("{text}");

    let mut total = 0;
    let r = &mut total;
    add_twice(r, 10);
    *r += 1;
    println!("total = {total}");

    let mut names = vec![String::from("Ada")];
    let first = &names[0];
    println!("first is {first}");
    names.push(String::from("Grace"));
    println!("{names:?}");
}

fn increment(n: &mut i32) {
    *n += 1;
}

fn add_bonus(scores: &mut [i32], bonus: i32) {
    for score in scores {
        *score += bonus;
    }
}

fn add_twice(target: &mut i32, amount: i32) {
    *target += amount;
    *target += amount;
}
