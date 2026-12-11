//! HTTP is text over TCP: a request line, headers, an empty line, then a body. A server
//! and a client written by hand, to see exactly what goes over the connection.
use std::io;
use std::net::SocketAddr;

use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{TcpListener, TcpStream};

/// Reads one request and writes one response, then closes the connection.
async fn handle(stream: TcpStream) -> io::Result<()> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);

    // The request line: method, path and version, such as "GET /books HTTP/1.1".
    let mut request_line = String::new();
    reader.read_line(&mut request_line).await?;

    // Then headers, one per line, until an empty line.
    let mut headers = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).await?;
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        headers.push(line.to_string());
    }

    let mut parts = request_line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let (status, body) = match (method, path) {
        ("GET", "/") => ("200 OK", String::from("Hello from a hand-written server\n")),
        ("GET", "/headers") => ("200 OK", format!("You sent {} headers\n", headers.len())),
        _ => ("404 Not Found", String::from("Nothing here\n")),
    };

    // The response: a status line, headers, an empty line and the body. Lines end with
    // "\r\n", and Content-Length says where the body ends.
    let response = format!(
        "HTTP/1.1 {status}\r\n\
         Content-Type: text/plain\r\n\
         Content-Length: {}\r\n\
         Connection: close\r\n\
         \r\n\
         {body}",
        body.len()
    );
    writer.write_all(response.as_bytes()).await
}

/// Sends a GET request by hand and returns the whole response as text.
async fn get(address: SocketAddr, path: &str) -> io::Result<String> {
    let mut stream = TcpStream::connect(address).await?;
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: localhost\r\nUser-Agent: ch24-http\r\nConnection: close\r\n\r\n"
    );
    stream.write_all(request.as_bytes()).await?;
    let mut response = String::new();
    stream.read_to_string(&mut response).await?;
    Ok(response)
}

#[tokio::main]
async fn main() -> io::Result<()> {
    // Port 0 asks the system for any free port.
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    tokio::spawn(async move {
        loop {
            let Ok((stream, _)) = listener.accept().await else {
                break;
            };
            tokio::spawn(async move {
                if let Err(error) = handle(stream).await {
                    eprintln!("connection failed: {error}");
                }
            });
        }
    });

    for path in ["/", "/headers", "/missing"] {
        println!("--- GET {path}");
        // Shown with "\r\n" as plain line breaks.
        print!("{}", get(address, path).await?.replace("\r\n", "\n"));
    }
    Ok(())
}
