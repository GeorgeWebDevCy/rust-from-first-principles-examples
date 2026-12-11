//! `MaybeUninit`: memory that may not hold a value yet.
use std::mem::MaybeUninit;

use ch26_uninit::StackVec;

fn main() {
    // Filling an array one element at a time, without a placeholder value first.
    let mut names: [MaybeUninit<String>; 3] = [const { MaybeUninit::uninit() }; 3];
    for (i, slot) in names.iter_mut().enumerate() {
        slot.write(format!("buoy {}", i + 1));
    }
    // SAFETY: every element was written in the loop above, and an array of
    // `MaybeUninit<String>` has the same layout as an array of `String`. Reading moves
    // the strings out; `MaybeUninit` never drops them, so they're dropped once.
    let names: [String; 3] = unsafe { (&raw const names).cast::<[String; 3]>().read() };
    println!("{names:?}");

    let mut stack: StackVec<String, 2> = StackVec::new();
    stack.push(String::from("fog")).unwrap();
    stack.push(String::from("tide")).unwrap();
    match stack.push(String::from("gulls")) {
        Ok(()) => println!("pushed"),
        Err(value) => println!("full: got {value:?} back"),
    }
    println!("{:?}", stack.as_slice());
    println!("popped {:?}, {} left", stack.pop(), stack.len());
    println!(
        "a StackVec<u64, 8> takes {} bytes",
        size_of::<StackVec<u64, 8>>()
    );
}
