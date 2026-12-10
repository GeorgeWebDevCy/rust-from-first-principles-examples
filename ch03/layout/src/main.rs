use std::mem::{size_of, size_of_val};

fn main() {
    println!(
        "u8 {}, i32 {}, i64 {}, u128 {}",
        size_of::<u8>(),
        size_of::<i32>(),
        size_of::<i64>(),
        size_of::<u128>()
    );
    println!(
        "f64 {}, bool {}, char {}, () {}",
        size_of::<f64>(),
        size_of::<bool>(),
        size_of::<char>(),
        size_of::<()>()
    );
    println!(
        "usize {} on this {}-bit platform",
        size_of::<usize>(),
        usize::BITS
    );
    println!(
        "(u8, u32) {}, [u16; 5] {}",
        size_of::<(u8, u32)>(),
        size_of::<[u16; 5]>()
    );
    println!(
        "&u8 {}, &[u8] {}, &str {}",
        size_of::<&u8>(),
        size_of::<&[u8]>(),
        size_of::<&str>()
    );
    println!(
        "String {}, Vec<u8> {}, Box<u8> {}",
        size_of::<String>(),
        size_of::<Vec<u8>>(),
        size_of::<Box<u8>>()
    );
    println!(
        "Option<u32> {}, Option<&u32> {}",
        size_of::<Option<u32>>(),
        size_of::<Option<&u32>>()
    );

    let text = String::from("lighthouse");
    println!(
        "text: {} bytes on the stack, {} bytes of text on the heap",
        size_of_val(&text),
        text.len()
    );
}
