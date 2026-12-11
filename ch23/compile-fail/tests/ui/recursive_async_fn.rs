// An async fn's future contains its own state, so direct recursion would be infinite.
async fn count_down(n: u32) {
    if n > 0 {
        println!("{n}");
        count_down(n - 1).await;
    }
}

#[tokio::main]
async fn main() {
    count_down(3).await;
}
