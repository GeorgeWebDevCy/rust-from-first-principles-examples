// `unsafe impl` is only for unsafe traits.
struct Tide;

unsafe impl Clone for Tide {
    fn clone(&self) -> Tide {
        Tide
    }
}

fn main() {}
