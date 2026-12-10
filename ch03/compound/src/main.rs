fn main() {
    let point = (3, -2);
    let (x, y) = point;
    println!("x = {x}, y = {y}, second = {}", point.1);
    let record: (&str, u32, f64) = ("Ada", 36, 1.5);
    println!("{record:?}");

    let days = ["Mon", "Tue", "Wed", "Thu", "Fri"];
    let zeros = [0u8; 4];
    println!("{} days, starting {}; {zeros:?}", days.len(), days[0]);

    let midweek = &days[1..4];
    println!("{midweek:?} has {} days", midweek.len());

    let scores = vec![90, 72, 85];
    println!("{} {} {}", sum(&[3, 4, 5]), sum(&scores), sum(&scores[1..]));
}

fn sum(values: &[i32]) -> i32 {
    let mut total = 0;
    for value in values {
        total += value;
    }
    total
}
