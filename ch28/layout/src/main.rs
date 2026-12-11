//! Where the bytes go: padding, field order, niches, enum sizes, and two ways to lay
//! out many records.
use std::mem::{align_of, offset_of, size_of};
use std::num::NonZeroU32;

/// Rust may reorder these fields to waste less space.
#[allow(dead_code)]
struct Reading {
    flag: u8,
    depth: u32,
    level: u8,
}

/// The same fields, in the order written, as C would lay them out.
#[allow(dead_code)]
#[repr(C)]
struct ReadingC {
    flag: u8,
    depth: u32,
    level: u8,
}

#[allow(dead_code)]
enum Shape {
    Dot,
    Circle(f64),
    Rectangle(f64, f64),
}

/// Clippy's `large_enum_variant` lint warns about this enum, suggesting a `Box`.
#[allow(dead_code, clippy::large_enum_variant)]
enum Event {
    Click(u32, u32),
    Upload([u8; 1024]),
}

#[allow(dead_code)]
enum SmallEvent {
    Click(u32, u32),
    Upload(Box<[u8; 1024]>),
}

/// One particle: its fields side by side ("array of structs" when there are many).
#[allow(dead_code)]
struct Particle {
    x: f32,
    y: f32,
    alive: bool,
}

/// Many particles, one field at a time ("struct of arrays").
struct Particles {
    xs: Vec<f32>,
    ys: Vec<f32>,
    alive: Vec<bool>,
}

fn padding() {
    println!(
        "Reading: {} bytes, align {}; depth at {}, flag at {}, level at {}",
        size_of::<Reading>(),
        align_of::<Reading>(),
        offset_of!(Reading, depth),
        offset_of!(Reading, flag),
        offset_of!(Reading, level),
    );
    println!(
        "ReadingC: {} bytes, align {}; flag at {}, depth at {}, level at {}",
        size_of::<ReadingC>(),
        align_of::<ReadingC>(),
        offset_of!(ReadingC, flag),
        offset_of!(ReadingC, depth),
        offset_of!(ReadingC, level),
    );
}

fn niches() {
    println!(
        "u32 {}, Option<u32> {}, Option<NonZeroU32> {}",
        size_of::<u32>(),
        size_of::<Option<u32>>(),
        size_of::<Option<NonZeroU32>>()
    );
    println!(
        "Box<u8> {}, Option<Box<u8>> {}, &str {}, Option<&str> {}",
        size_of::<Box<u8>>(),
        size_of::<Option<Box<u8>>>(),
        size_of::<&str>(),
        size_of::<Option<&str>>()
    );
    println!(
        "bool {}, Option<bool> {}, char {}, Option<char> {}",
        size_of::<bool>(),
        size_of::<Option<bool>>(),
        size_of::<char>(),
        size_of::<Option<char>>()
    );
    println!(
        "String {}, Option<String> {}, Vec<u8> {}, Box<[u8]> {}",
        size_of::<String>(),
        size_of::<Option<String>>(),
        size_of::<Vec<u8>>(),
        size_of::<Box<[u8]>>()
    );
}

fn enums() {
    println!("Shape: {} bytes", size_of::<Shape>());
    println!(
        "Event: {} bytes, SmallEvent: {} bytes",
        size_of::<Event>(),
        size_of::<SmallEvent>()
    );
}

fn particles() {
    let count = 1000;
    let structs: Vec<Particle> = (0..count)
        .map(|i| Particle {
            x: i as f32,
            y: 0.0,
            alive: true,
        })
        .collect();
    let arrays = Particles {
        xs: (0..count).map(|i| i as f32).collect(),
        ys: vec![0.0; count],
        alive: vec![true; count],
    };
    let struct_bytes = structs.len() * size_of::<Particle>();
    let array_bytes = arrays.xs.len() * size_of::<f32>()
        + arrays.ys.len() * size_of::<f32>()
        + arrays.alive.len() * size_of::<bool>();
    println!("{count} particles: {struct_bytes} bytes as structs, {array_bytes} bytes as arrays");
    println!(
        "summing x reads {struct_bytes} bytes from the structs, {} from the arrays",
        arrays.xs.len() * size_of::<f32>()
    );
    println!(
        "particles per 64-byte cache line: {} as structs, {} xs as arrays",
        64 / size_of::<Particle>(),
        64 / size_of::<f32>()
    );
}

fn main() {
    padding();
    niches();
    enums();
    particles();
}
