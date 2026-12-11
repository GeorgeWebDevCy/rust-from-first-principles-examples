//! `Read`, `Write` and `BufRead`: code that works with any source or destination.
use std::io::{self, BufRead, Cursor, Read, Write};

/// Numbers each line of `input` into `output`, and returns how many lines there were.
/// It neither knows nor cares whether these are files, sockets or memory.
fn number_lines(input: impl BufRead, mut output: impl Write) -> io::Result<usize> {
    let mut count = 0;
    for line in input.lines() {
        count += 1;
        writeln!(output, "{count:>3} | {}", line?)?;
    }
    Ok(count)
}

/// A writer that counts the bytes passing through it to another writer.
struct Counting<W> {
    inner: W,
    bytes: usize,
}

impl<W: Write> Write for Counting<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let written = self.inner.write(buf)?;
        self.bytes += written;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

fn main() -> io::Result<()> {
    // Bytes in memory can be read like a file, through `Cursor`.
    let text = "fog\nships\ngulls\n";
    let mut captured = Vec::new();
    let lines = number_lines(Cursor::new(text), &mut captured)?;
    print!("{}", String::from_utf8_lossy(&captured));
    println!("{lines} lines, {} bytes written to a Vec", captured.len());

    // The same function writing to standard output, through a lock held once.
    let stdout = io::stdout();
    let mut counting = Counting {
        inner: stdout.lock(),
        bytes: 0,
    };
    number_lines(Cursor::new("harbour\n"), &mut counting)?;
    let written = counting.bytes;
    drop(counting);
    println!("{written} bytes went to standard output");

    // `read` fills a buffer and returns how much it read: 0 means the end.
    let mut source = Cursor::new(b"0123456789".to_vec());
    let mut buffer = [0u8; 4];
    loop {
        let n = source.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        println!("read {n}: {:?}", String::from_utf8_lossy(&buffer[..n]));
    }

    // `io::copy` moves everything from a reader to a writer.
    let mut sink = Vec::new();
    let copied = io::copy(&mut Cursor::new("copied"), &mut sink)?;
    println!("io::copy moved {copied} bytes");

    // Errors and diagnostics go to standard error, so they don't mix with output.
    eprintln!("this line goes to standard error");
    Ok(())
}
