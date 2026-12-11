// A struct holding a raw pointer can't be sent to another thread until it promises
// that's safe, with `unsafe impl Send`.
struct Buffer {
    start: *mut u8,
}

fn main() {
    let mut byte = 0u8;
    let buffer = Buffer { start: &raw mut byte };
    std::thread::spawn(move || {
        drop(buffer);
    });
}
