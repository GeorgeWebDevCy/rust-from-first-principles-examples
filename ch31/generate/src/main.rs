//! Runs a small quantised language model on the CPU and streams its answer.
//! The first run downloads about 500 MB of weights and a 7 MB tokenizer from
//! the Hugging Face Hub; later runs read the cached files.

use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use candle_core::quantized::gguf_file;
use candle_core::{Device, Tensor};
use candle_transformers::generation::{LogitsProcessor, Sampling};
use candle_transformers::models::quantized_qwen2::ModelWeights;
use hf_hub::HFClientSync;
use tokenizers::Tokenizer;

const MAX_NEW_TOKENS: usize = 120;

fn fetch(owner: &str, name: &str, file: &str) -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    let client = HFClientSync::new()?;
    Ok(client
        .model(owner, name)
        .download_file()
        .filename(file)
        .send()?)
}

/// Wraps a question in the chat format the model was trained on.
fn chat_prompt(system: &str, user: &str) -> String {
    format!(
        "<|im_start|>system\n{system}<|im_end|>\n\
         <|im_start|>user\n{user}<|im_end|>\n\
         <|im_start|>assistant\n"
    )
}

/// Decodes the whole answer so far and returns only the part not yet printed.
/// Decoding token by token would split characters made of several tokens.
fn new_text(
    tokenizer: &Tokenizer,
    tokens: &[u32],
    printed: &mut usize,
) -> Result<String, Box<dyn Error + Send + Sync>> {
    let text = tokenizer.decode(tokens, true)?;
    if text.len() > *printed && text.is_char_boundary(*printed) && !text.ends_with('\u{FFFD}') {
        let fresh = text[*printed..].to_string();
        *printed = text.len();
        Ok(fresh)
    } else {
        Ok(String::new())
    }
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let device = Device::Cpu;
    let weights = fetch(
        "Qwen",
        "Qwen2.5-0.5B-Instruct-GGUF",
        "qwen2.5-0.5b-instruct-q4_k_m.gguf",
    )?;
    let tokenizer_path = fetch("Qwen", "Qwen2.5-0.5B-Instruct", "tokenizer.json")?;
    let tokenizer = Tokenizer::from_file(tokenizer_path)?;

    let loading = Instant::now();
    let mut file = File::open(&weights)?;
    let content = gguf_file::Content::read(&mut file)?;
    let mut model = ModelWeights::from_gguf(content, &mut file, &device)?;
    let name = weights.file_name().unwrap_or_default().to_string_lossy();
    println!("loaded {name} in {:.1?}", loading.elapsed());

    let prompt = chat_prompt(
        "You answer in two short sentences.",
        "Why do lighthouses flash in different patterns?",
    );
    let prompt_tokens = tokenizer.encode(prompt, false)?.get_ids().to_vec();
    let end = tokenizer
        .token_to_id("<|im_end|>")
        .ok_or("the tokenizer has no <|im_end|> token")?;
    let mut sampler = LogitsProcessor::from_sampling(
        42,
        Sampling::TopP {
            p: 0.9,
            temperature: 0.7,
        },
    );

    // The prompt goes through the model in one pass, filling its cache.
    let started = Instant::now();
    let input = Tensor::new(prompt_tokens.as_slice(), &device)?.unsqueeze(0)?;
    let logits = model.forward(&input, 0)?.squeeze(0)?;
    let mut next = sampler.sample(&logits)?;
    let prompt_time = started.elapsed();

    // Each new token goes through on its own, reusing the cache.
    let mut answer = Vec::new();
    let mut printed = 0;
    let generating = Instant::now();
    while next != end && answer.len() < MAX_NEW_TOKENS {
        answer.push(next);
        print!("{}", new_text(&tokenizer, &answer, &mut printed)?);
        std::io::stdout().flush()?;
        let input = Tensor::new(&[next], &device)?.unsqueeze(0)?;
        let position = prompt_tokens.len() + answer.len() - 1;
        let logits = model.forward(&input, position)?.squeeze(0)?;
        next = sampler.sample(&logits)?;
    }
    let generation_time = generating.elapsed();
    println!();
    println!(
        "prompt: {} tokens in {:.2?} ({:.0} tokens/s)",
        prompt_tokens.len(),
        prompt_time,
        prompt_tokens.len() as f64 / prompt_time.as_secs_f64()
    );
    println!(
        "answer: {} tokens in {:.2?} ({:.1} tokens/s)",
        answer.len(),
        generation_time,
        answer.len() as f64 / generation_time.as_secs_f64()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_ends_where_the_answer_starts() {
        let prompt = chat_prompt("Be brief.", "Hello?");
        assert!(prompt.starts_with("<|im_start|>system\nBe brief.<|im_end|>\n"));
        assert!(prompt.ends_with("<|im_start|>assistant\n"));
    }
}
