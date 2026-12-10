// `Drop::drop` runs automatically; calling it yourself is not allowed.
struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop");
    }
}

fn main() {
    let n = Noisy;
    n.drop();
}
