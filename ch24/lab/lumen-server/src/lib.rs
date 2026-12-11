//! A query server for Lumen. It speaks HTTP, through the [`http`] module, or a simple
//! line protocol of its own: clients send one query per line over TCP, and get back
//! the best matches, one per line, followed by an empty line. Each match is its score
//! and its path, separated by a tab:
//!
//! ```text
//! > fog AND harbour
//! < 3.00  library/coast/harbour.txt
//! < 2.00  data/second.txt
//! <
//! ```
//!
//! A query that can't be parsed gets a single line starting with `error:`, then the
//! empty line. The index is built once and shared, read-only, by every connection.
pub mod http;

use std::future::Future;
use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use lumen_core::{Count, Index, Query, Tokenizer};
use tokio::io::{AsyncBufReadExt, AsyncWrite, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinSet;
use tokio::time::timeout;

/// How long open connections may take to finish once the server is told to stop.
pub const GRACE: Duration = Duration::from_secs(1);

/// What the server shares with every connection.
pub struct Shared<T> {
    pub index: Index<T>,
    /// The most matches to send for one query.
    pub top: usize,
}

/// Accepts connections on `listener`, each served by a task of its own, until
/// `shutdown` completes. Then it stops accepting, gives open connections up to
/// [`GRACE`] to finish, and closes any that haven't.
pub async fn serve<T>(
    listener: TcpListener,
    shared: Arc<Shared<T>>,
    shutdown: impl Future<Output = ()>,
) -> io::Result<()>
where
    T: Tokenizer + Send + Sync + 'static,
{
    let mut connections = JoinSet::new();
    tokio::pin!(shutdown);
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let (stream, peer) = accepted?;
                let shared = Arc::clone(&shared);
                connections.spawn(async move {
                    if let Err(error) = handle(stream, &shared).await {
                        eprintln!("lumen-serve: {peer}: {error}");
                    }
                });
            }
            // Tasks that have finished are collected as we go, so the set stays small.
            Some(_) = connections.join_next(), if !connections.is_empty() => {}
            () = &mut shutdown => break,
        }
    }
    drop(listener);
    let finished = timeout(GRACE, async {
        while connections.join_next().await.is_some() {}
    })
    .await;
    if finished.is_err() {
        // Dropping the set aborts every task still in it.
        eprintln!("lumen-serve: closing {} connections", connections.len());
    }
    Ok(())
}

/// Answers one client's queries until it closes the connection or sends "quit".
async fn handle<T: Tokenizer>(stream: TcpStream, shared: &Shared<T>) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut lines = BufReader::new(reader).lines();
    while let Some(line) = lines.next_line().await? {
        let line = line.trim();
        if line == "quit" {
            break;
        }
        if !line.is_empty() {
            answer(line, shared, &mut writer).await?;
        }
    }
    Ok(())
}

/// Runs one query and writes its reply, ending with an empty line.
pub async fn answer<T: Tokenizer>(
    text: &str,
    shared: &Shared<T>,
    out: &mut (impl AsyncWrite + Unpin),
) -> io::Result<()> {
    // The reply is built in memory first: searching takes no `.await`, and the
    // writes then go out together.
    let mut reply = String::new();
    match Query::parse(text) {
        Ok(query) => {
            for (id, score) in query
                .ranked(&shared.index, &Count)
                .into_iter()
                .take(shared.top)
            {
                if let Some(document) = shared.index.document(id) {
                    reply.push_str(&format!("{score:.2}\t{}\n", document.path()));
                }
            }
        }
        Err(error) => reply.push_str(&format!("error: {error}\n")),
    }
    reply.push('\n');
    out.write_all(reply.as_bytes()).await?;
    out.flush().await
}

/// Binds a listener, on all interfaces only if asked: by default only this computer
/// can connect.
pub async fn bind(port: u16, public: bool) -> io::Result<TcpListener> {
    let host = if public { [0, 0, 0, 0] } else { [127, 0, 0, 1] };
    TcpListener::bind(SocketAddr::from((host, port))).await
}
