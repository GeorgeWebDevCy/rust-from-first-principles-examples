//! `lumen-serve`: index files once, then answer queries over HTTP, or Lumen's line
//! protocol, until Ctrl+C.
use std::error::Error;
use std::io::IsTerminal;
use std::num::NonZero;
use std::process;
use std::sync::Arc;

use clap::{Parser, ValueEnum};
use lumen_core::parallel::default_jobs;
use lumen_core::{LumenError, Stemming, Tokenizer, Words, index_paths};
use lumen_server::http::serve_http;
use lumen_server::{Shared, bind, serve};

/// Answer Lumen queries over HTTP, or over TCP one line at a time.
#[derive(Parser)]
#[command(name = "lumen-serve", version)]
struct Args {
    /// The files to index, and folders whose .txt and .md files to index
    #[arg(required = true)]
    files: Vec<String>,
    /// What clients speak
    #[arg(long, value_enum, default_value_t = Protocol::Http)]
    protocol: Protocol,
    /// The port to listen on; 0 picks a free one
    #[arg(long, default_value_t = 7878)]
    port: u16,
    /// Accept connections from other computers, not just this one
    #[arg(long)]
    public: bool,
    /// Send at most N matches for each query
    #[arg(long, value_name = "N", default_value_t = 10)]
    top: usize,
    /// Treat simple plurals as the same word
    #[arg(long)]
    stem: bool,
    /// Read and tokenize files on N threads [default: one per processor]
    #[arg(long, value_name = "N")]
    jobs: Option<NonZero<usize>>,
}

#[derive(Clone, Copy, PartialEq, ValueEnum)]
enum Protocol {
    /// A JSON API: GET /search?q=QUERY, /documents/ID and /health
    Http,
    /// One query per line, one match per line in reply
    Lines,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    // Requests are logged to standard error, like the program's other messages.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_target(false)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    let result = if args.stem {
        run(&args, Stemming).await
    } else {
        run(&args, Words).await
    };
    if let Err(error) = result {
        // The error, then each of its causes, as `lumen` reports them.
        let mut text = error.to_string();
        let mut cause = error.source();
        while let Some(next) = cause {
            text.push_str(&format!(": {next}"));
            cause = next.source();
        }
        eprintln!("lumen-serve: {text}");
        process::exit(error.exit_code());
    }
}

async fn run<T>(args: &Args, tokenizer: T) -> Result<(), LumenError>
where
    T: Tokenizer + Send + Sync + 'static,
{
    let jobs = args.jobs.map_or_else(default_jobs, NonZero::get);
    // Indexing is CPU work on threads of its own: it runs before serving starts, so
    // blocking this task while it runs is harmless.
    let indexed = index_paths(&args.files, tokenizer, jobs)?;
    for path in &indexed.skipped {
        eprintln!("lumen-serve: skipped {path}: not UTF-8 text");
    }
    let listener = bind(args.port, args.public)
        .await
        .map_err(LumenError::Serve)?;
    let address = listener.local_addr().map_err(LumenError::Serve)?;
    let scheme = if args.protocol == Protocol::Http {
        "http://"
    } else {
        ""
    };
    eprintln!(
        "lumen-serve: {} documents, listening on {scheme}{address}",
        indexed.index.len()
    );
    let shared = Arc::new(Shared {
        index: indexed.index,
        top: args.top,
    });
    let shutdown = async {
        // If Ctrl+C can't be watched for, the server runs until it's killed.
        if tokio::signal::ctrl_c().await.is_err() {
            std::future::pending::<()>().await;
        }
    };
    match args.protocol {
        Protocol::Http => serve_http(listener, shared, shutdown).await,
        Protocol::Lines => serve(listener, shared, shutdown).await,
    }
    .map_err(LumenError::Serve)?;
    eprintln!("lumen-serve: stopped");
    Ok(())
}
