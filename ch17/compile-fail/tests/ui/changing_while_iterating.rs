// The loop borrows `queue`, so the body can't change it.
fn main() {
    let mut queue = vec![1, 2, 3];
    for item in &queue {
        if *item == 2 {
            queue.push(4);
        }
    }
}
