//! Exercise 2: run this to check your predictions.
fn main() {
    println!("17 / 5 = {}", 17 / 5);
    println!("-17 % 5 = {}", -17 % 5);
    println!("17.0 / 5.0 = {}", 17.0 / 5.0);
    println!("255u8 as i8 = {}", 255u8 as i8);
    println!("-1i8 as u8 = {}", -1i8 as u8);
    println!("2.9 as u8 = {}", 2.9_f64 as u8);
    println!("-2.9 as i8 = {}", -2.9_f64 as i8);
    println!("u8::try_from(-1) = {:?}", u8::try_from(-1_i32));
    println!("i16::MAX.checked_mul(2) = {:?}", i16::MAX.checked_mul(2));
    println!("200u8.saturating_add(100) = {}", 200u8.saturating_add(100));
    println!("200u8.wrapping_add(100) = {}", 200u8.wrapping_add(100));
}
