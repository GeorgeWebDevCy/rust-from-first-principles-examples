fn main() {
    let mut power = 1;
    let first_over_1000 = loop {
        power *= 2;
        if power > 1000 {
            break power;
        }
    };
    println!("first power of two over 1000: {first_over_1000}");

    let mut countdown = 3;
    while countdown > 0 {
        print!("{countdown}... ");
        countdown -= 1;
    }
    println!("lift-off!");

    for i in 1..=3 {
        print!("{i} ");
    }
    for i in (0..10).rev().step_by(3) {
        print!("{i} ");
    }
    println!();

    let mut odd_total = 0;
    for n in 1..=10 {
        if n % 2 == 0 {
            continue;
        }
        odd_total += n;
    }
    println!("1 + 3 + 5 + 7 + 9 = {odd_total}");

    let grid = [[3, 8, 1], [9, 4, 7], [2, 6, 5]];
    let mut found = None;
    'rows: for (r, row) in grid.iter().enumerate() {
        for (c, &value) in row.iter().enumerate() {
            if value == 7 {
                found = Some((r, c));
                break 'rows;
            }
        }
    }
    println!("7 is at {found:?}");
}
