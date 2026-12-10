//! Exercise 5: run this to check your size predictions.
use std::mem::size_of;

fn main() {
    println!("(u32, u8, u8)        {}", size_of::<(u32, u8, u8)>());
    println!("(u8, u16, u8)        {}", size_of::<(u8, u16, u8)>());
    println!("(u64, u8)            {}", size_of::<(u64, u8)>());
    println!("[u8; 0]              {}", size_of::<[u8; 0]>());
    println!("Option<bool>         {}", size_of::<Option<bool>>());
    println!("Option<char>         {}", size_of::<Option<char>>());
    println!("Option<Option<bool>> {}", size_of::<Option<Option<bool>>>());
    println!("Option<u64>          {}", size_of::<Option<u64>>());
}
