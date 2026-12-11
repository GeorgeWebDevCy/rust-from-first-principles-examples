// `.await` can only be used inside an async function or block.
async fn answer() -> u32 {
    42
}

fn main() {
    let value = answer().await;
    println!("{value}");
}
