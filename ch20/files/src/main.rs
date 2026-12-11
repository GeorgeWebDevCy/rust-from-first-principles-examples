//! Reading and writing files, whole and line by line, and what can go wrong.
use std::fs::{self, File, OpenOptions};
use std::io::{self, BufRead, BufReader, BufWriter, ErrorKind, Write};
use std::path::Path;

fn main() -> io::Result<()> {
    // A folder of our own to work in, removed at the end.
    let folder = std::env::temp_dir().join(format!("ch20-files-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let notes = folder.join("notes.txt");

    // Whole files: one call each way.
    fs::write(&notes, "fog\nships\n")?;
    let text = fs::read_to_string(&notes)?;
    println!("read {} bytes: {text:?}", text.len());

    // Appending, with OpenOptions.
    let mut file = OpenOptions::new().append(true).open(&notes)?;
    writeln!(file, "gulls")?;
    drop(file);

    // Line by line, through a buffer.
    let reader = BufReader::new(File::open(&notes)?);
    for (number, line) in reader.lines().enumerate() {
        println!("{}: {}", number + 1, line?);
    }

    // Many small writes go through a BufWriter, which makes few system calls.
    let report = folder.join("report.txt");
    let mut out = BufWriter::new(File::create(&report)?);
    for i in 1..=1000 {
        writeln!(out, "line {i}")?;
    }
    out.flush()?; // report errors now, rather than lose them when `out` is dropped
    drop(out);
    println!("report: {} bytes", fs::metadata(&report)?.len());

    // Errors carry a kind, which a program can act on.
    match File::open(folder.join("missing.txt")) {
        Ok(_) => println!("opened?"),
        Err(error) if error.kind() == ErrorKind::NotFound => println!("missing.txt: not found"),
        Err(error) => return Err(error),
    }
    println!("first line: {:?}", first_line(&notes)?);

    fs::remove_dir_all(&folder)?;
    println!("cleaned up: {}", !folder.exists());
    Ok(())
}

/// The first line of a file, without reading the rest of it.
fn first_line(path: &Path) -> io::Result<String> {
    let mut line = String::new();
    BufReader::new(File::open(path)?).read_line(&mut line)?;
    Ok(line.trim_end().to_string())
}
