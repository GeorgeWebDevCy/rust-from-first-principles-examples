fn main() {
    let reply: Result<u32, u32> = Ok(200);
    match reply {
        Ok(code) | Err(_) => println!("{code}"),
    }
}
