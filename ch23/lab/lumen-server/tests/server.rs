//! The server, run in the test's own runtime and spoken to over real TCP connections.
use std::sync::Arc;
use std::time::Duration;

use lumen_core::{Index, Words};
use lumen_server::{Shared, bind, serve};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::sync::oneshot;

fn shared() -> Arc<Shared<Words>> {
    let mut index = Index::new();
    index.add("a.txt", String::from("Fog over the harbour. Fog again."));
    index.add("b.txt", String::from("Ships in the harbour."));
    index.add("c.txt", String::from("Gulls over the sea."));
    Arc::new(Shared { index, top: 10 })
}

/// A client: sends a query and reads the reply up to its empty line.
struct Client {
    lines: tokio::io::Lines<BufReader<tokio::net::tcp::OwnedReadHalf>>,
    writer: tokio::net::tcp::OwnedWriteHalf,
}

impl Client {
    async fn connect(address: std::net::SocketAddr) -> Client {
        let (reader, writer) = TcpStream::connect(address).await.unwrap().into_split();
        Client {
            lines: BufReader::new(reader).lines(),
            writer,
        }
    }

    async fn ask(&mut self, query: &str) -> Vec<String> {
        self.writer
            .write_all(format!("{query}\n").as_bytes())
            .await
            .unwrap();
        let mut reply = Vec::new();
        while let Some(line) = self.lines.next_line().await.unwrap() {
            if line.is_empty() {
                return reply;
            }
            reply.push(line);
        }
        panic!("the server closed the connection mid-reply");
    }
}

#[tokio::test]
async fn clients_are_answered_at_the_same_time_and_the_server_stops() {
    let listener = bind(0, false).await.unwrap();
    let address = listener.local_addr().unwrap();
    let (stop, stopped) = oneshot::channel::<()>();
    let server = tokio::spawn(serve(listener, shared(), async {
        let _ = stopped.await;
    }));

    // Two clients connected at once, asking in turn.
    let mut first = Client::connect(address).await;
    let mut second = Client::connect(address).await;
    assert_eq!(first.ask("harbour").await, ["1.00\ta.txt", "1.00\tb.txt"]);
    assert_eq!(
        second.ask("fog OR gulls").await,
        ["2.00\ta.txt", "1.00\tc.txt"]
    );
    assert_eq!(first.ask("whales").await, Vec::<String>::new());
    assert_eq!(
        second.ask("fog AND").await,
        ["error: the query ends too early"]
    );

    // "quit" closes one connection; the other still works.
    first.writer.write_all(b"quit\n").await.unwrap();
    assert!(first.lines.next_line().await.unwrap().is_none());
    assert_eq!(second.ask("ships").await, ["1.00\tb.txt"]);

    // Shutting down: open connections get their grace period, then the server returns.
    stop.send(()).unwrap();
    let result = tokio::time::timeout(Duration::from_secs(5), server).await;
    assert!(result.expect("the server stopped in time").unwrap().is_ok());
    assert!(
        TcpStream::connect(address).await.is_err(),
        "no longer listening"
    );
}

#[tokio::test]
async fn top_limits_the_reply() {
    let mut index = Index::new();
    for i in 0..30 {
        index.add(&format!("{i:02}.txt"), String::from("fog"));
    }
    let shared = Arc::new(Shared { index, top: 3 });
    let mut out = Vec::new();
    lumen_server::answer("fog", &shared, &mut out)
        .await
        .unwrap();
    assert_eq!(
        String::from_utf8(out).unwrap(),
        "1.00\t00.txt\n1.00\t01.txt\n1.00\t02.txt\n\n"
    );
}
