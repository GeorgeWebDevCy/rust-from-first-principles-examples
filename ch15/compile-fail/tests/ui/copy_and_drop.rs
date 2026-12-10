// A type that runs code when dropped can't also be `Copy`.
#[derive(Clone, Copy)]
struct Handle(u32);

impl Drop for Handle {
    fn drop(&mut self) {
        println!("closing {}", self.0);
    }
}

fn main() {
    let _h = Handle(1);
}
