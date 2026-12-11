//! Async file I/O, and running blocking or heavy work without stalling other tasks.
use std::io;

use tokio::fs;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::task::JoinSet;

#[tokio::main]
async fn main() -> io::Result<()> {
    let folder = std::env::temp_dir().join(format!("ch23-files-{}", std::process::id()));
    fs::create_dir_all(&folder).await?;

    // Write three files at once: each write is a task in the set.
    let notes = [
        ("a.txt", "fog\nships\n"),
        ("b.txt", "harbour\n"),
        ("c.txt", "gulls\nwaves\nrain\n"),
    ];
    let mut writes = JoinSet::new();
    for (name, text) in notes {
        let path = folder.join(name);
        writes.spawn(async move { fs::write(path, text).await });
    }
    while let Some(result) = writes.join_next().await {
        result.expect("the task didn't panic")?;
    }

    // Read them back at once, counting lines. Results arrive as tasks finish.
    let mut reads = JoinSet::new();
    for (name, _) in notes {
        let path = folder.join(name);
        reads.spawn(async move {
            let file = fs::File::open(path).await?;
            let mut lines = BufReader::new(file).lines();
            let mut count = 0;
            while lines.next_line().await?.is_some() {
                count += 1;
            }
            Ok::<_, io::Error>((name, count))
        });
    }
    let mut counts = Vec::new();
    while let Some(result) = reads.join_next().await {
        counts.push(result.expect("the task didn't panic")?);
    }
    counts.sort();
    println!("lines: {counts:?}");

    // Appending, through an async writer.
    let mut log = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join("log.txt"))
        .await?;
    log.write_all(b"started\n").await?;
    log.write_all(b"finished\n").await?;
    log.flush().await?;
    println!(
        "log: {:?}",
        fs::read_to_string(folder.join("log.txt")).await?
    );

    // Heavy computation goes to a thread meant for blocking work.
    let primes = tokio::task::spawn_blocking(|| {
        (2..200_000u64)
            .filter(|n| {
                (2..)
                    .take_while(|d| d * d <= *n)
                    .all(|d| !n.is_multiple_of(d))
            })
            .count()
    })
    .await
    .expect("the computation didn't panic");
    println!("primes below 200,000: {primes}");

    fs::remove_dir_all(&folder).await?;
    Ok(())
}
