fn main() {
    let small: u8 = 255;
    let big = 4_000_000_000u32;
    let negative: i16 = -32_768;
    println!("{small} {big} {negative}");
    println!("u8 ranges from {} to {}", u8::MIN, u8::MAX);
    println!("i32 ranges from {} to {}", i32::MIN, i32::MAX);
    println!("{:#x} {:#o} {:#b} {}", 255, 8, 5, b'A');

    // Integer division rounds toward zero; % takes the sign of the left operand.
    println!(
        "7 / 2 = {}, -7 / 2 = {}, -7 % 2 = {}",
        7 / 2,
        -7 / 2,
        -7 % 2
    );

    let level: u8 = 250;
    println!("checked:     {:?}", level.checked_add(10));
    println!("wrapping:    {}", level.wrapping_add(10));
    println!("saturating:  {}", level.saturating_add(10));
    println!("overflowing: {:?}", level.overflowing_add(10));
}
