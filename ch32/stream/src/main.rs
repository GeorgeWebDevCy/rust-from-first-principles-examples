//! Streams a model's answer, printing each piece as it arrives, and measures how
//! long the first piece took and how fast the rest came.
use std::error::Error;
use std::io::Write;
use std::process::ExitCode;
use std::time::Instant;

use ch32_llm::{Chat, Client, Message};

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("stream: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let client = Client::from_env()?;
    let chat = Chat::new(vec![
        Message::system("You write short, plain descriptions."),
        Message::user("Describe a lighthouse at night in three sentences."),
    ])
    .temperature(0.7)
    .max_tokens(300);

    let started = Instant::now();
    let mut first = None;
    let mut out = std::io::stdout();
    let reply = client
        .stream(&chat, |piece| {
            first.get_or_insert_with(|| started.elapsed());
            // Print each piece at once; stdout normally waits for a whole line.
            print!("{piece}");
            out.flush().ok();
        })
        .await?;
    println!();

    // Timings go to standard error: they differ every run.
    let total = started.elapsed();
    if let (Some(first), Some(usage)) = (first, reply.usage) {
        let rest = (total - first).as_secs_f64();
        eprintln!(
            "first piece after {:.2} s; {} tokens in {:.2} s ({:.1} tokens/s after the first)",
            first.as_secs_f64(),
            usage.completion_tokens,
            total.as_secs_f64(),
            f64::from(usage.completion_tokens.saturating_sub(1)) / rest.max(f64::EPSILON)
        );
    }
    Ok(())
}
