// `flush` is a method of the `Write` trait, which must be in scope.
use std::fs::File;

fn main() -> std::io::Result<()> {
    let mut file = File::create("out.txt")?;
    file.flush()?;
    Ok(())
}
