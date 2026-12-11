//! Asks a model one question through the chat-completions protocol, and shows the
//! answer and what it cost in tokens. Set LLM_MODEL (and LLM_BASE_URL, and
//! LLM_API_KEY if the server needs one) first.
use std::error::Error;
use std::process::ExitCode;

use ch32_llm::{Chat, Client, Message};

/// The error and each of its causes, joined with ": ".
fn report(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(next) = cause {
        text.push_str(&format!(": {next}"));
        cause = next.source();
    }
    text
}

#[tokio::main]
async fn main() -> ExitCode {
    let question = std::env::args()
        .nth(1)
        .unwrap_or_else(|| String::from("Why do lighthouses flash in different patterns?"));
    match ask(&question).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ask: {}", report(error.as_ref()));
            ExitCode::FAILURE
        }
    }
}

async fn ask(question: &str) -> Result<(), Box<dyn Error>> {
    let client = Client::from_env()?;
    let chat = Chat::new(vec![
        Message::system("You answer in at most two short sentences."),
        Message::user(question),
    ])
    .temperature(0.2)
    .max_tokens(200);
    let reply = client.chat(&chat).await?;
    println!("{}", reply.message.content());
    if reply.finish_reason == "length" {
        println!("(cut off at the token limit)");
    }
    if let Some(usage) = reply.usage {
        println!(
            "[{}: {} tokens in, {} out]",
            client.model(),
            usage.prompt_tokens,
            usage.completion_tokens
        );
    }
    Ok(())
}
