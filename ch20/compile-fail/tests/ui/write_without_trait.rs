// `write_all` is a method of the `Write` trait, which must be in scope.
use std::fs::File;

fn main() -> std::io::Result<()> {
    let mut file = File::create("out.txt")?;
    file.write_all(b"fog\n")?;
    Ok(())
}
