fn main() {
    // `as` always compiles. Between number types it can lose information.
    println!("300 as u8   = {}", 300_i32 as u8);
    println!("-1 as u32   = {}", -1_i32 as u32);
    println!("3.99 as i32 = {}", 3.99_f64 as i32);
    println!("-5.0 as u8  = {}", -5.0_f64 as u8);
    println!("1e10 as i32 = {}", 1e10_f64 as i32);
    let not_a_number: f64 = "NaN".parse().unwrap();
    println!("NaN as i32  = {}", not_a_number as i32);

    // From and Into: only conversions that can never lose information.
    let small: u8 = 200;
    let wide = u32::from(small);
    let also_wide: i64 = small.into();
    println!("{wide} {also_wide}");

    // TryFrom: conversions that might not fit return a Result.
    println!("{:?}", u8::try_from(200_i32));
    println!("{:?}", u8::try_from(300_i32));

    // Parsing text into numbers also returns a Result.
    let answer: i32 = "42".parse().unwrap();
    println!("{answer} {:?}", "4x2".parse::<i32>());
}
