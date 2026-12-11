// A reference to a mutable static could see the value change under it.
static mut VISITS: u32 = 0;

fn main() {
    unsafe {
        VISITS += 1;
        let visits: &u32 = &VISITS;
        println!("{visits}");
    }
}
