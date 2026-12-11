//! Shows the settings a program would run with, and where each came from:
//! `config [FILE] [--sources N] [--embedder NAME]`.
use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use ch33_config::{Flags, Settings};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            let mut message = error.to_string();
            let mut source = error.source();
            while let Some(cause) = source {
                message.push_str(&format!(": {cause}"));
                source = cause.source();
            }
            eprintln!("config: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let mut file = None;
    let mut flags = Flags::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--sources" => {
                flags.sources = Some(args.next().ok_or("--sources needs a number")?.parse()?)
            }
            "--embedder" => flags.embedder = Some(args.next().ok_or("--embedder needs a name")?),
            _ => file = Some(PathBuf::from(arg)),
        }
    }
    let settings = Settings::load(file.as_deref(), |name| std::env::var(name).ok(), flags)?;
    println!(
        "embedder  {:<28} ({})",
        settings.embedder.value, settings.embedder.origin
    );
    println!(
        "sources   {:<28} ({})",
        settings.sources.value, settings.sources.origin
    );
    println!(
        "base_url  {:<28} ({})",
        settings.base_url.value, settings.base_url.origin
    );
    match &settings.model {
        Some(model) => println!("model     {:<28} ({})", model.value, model.origin),
        None => println!("model     (not set)"),
    }
    let key = if settings.api_key.is_some() {
        "set"
    } else {
        "not set"
    };
    println!("api key   {key}");
    Ok(())
}
