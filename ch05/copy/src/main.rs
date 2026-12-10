#[derive(Debug, Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");

    let scores = [90, 72, 85];
    let copied = scores;
    println!("{scores:?} {copied:?}");

    let start = Point { x: 1, y: 2 };
    let end = start;
    println!("{start:?} {end:?} {}", end.x + end.y);

    let pair = (7, String::from("seven"));
    let moved = pair;
    println!("{moved:?}");

    let names = vec![String::from("Ada"), String::from("Grace")];
    let mut copies = names.clone();
    copies.push(String::from("Linus"));
    println!("{} names, {} copies", names.len(), copies.len());
}
