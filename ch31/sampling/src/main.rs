//! Choosing the next token: from logits to probabilities, with temperature, and
//! sampling by argmax, top-k and top-p, using candle-transformers' processor.
use candle_core::{Device, Tensor};
use candle_transformers::generation::{LogitsProcessor, Sampling};

const WORDS: [&str; 5] = ["harbour", "sea", "fog", "barn", "piano"];

/// The softmax of `logits / temperature`, as plain numbers.
fn probabilities(logits: &[f32], temperature: f32) -> Vec<f32> {
    let scaled: Vec<f32> = logits.iter().map(|l| l / temperature).collect();
    let max = scaled.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = scaled.iter().map(|s| (s - max).exp()).collect();
    let total: f32 = exps.iter().sum();
    exps.iter().map(|e| e / total).collect()
}

/// How many times each word is chosen in `n` draws.
fn draw(sampling: Sampling, logits: &Tensor, n: usize) -> candle_core::Result<Vec<usize>> {
    // A fixed seed, so the draws are the same every run.
    let mut processor = LogitsProcessor::from_sampling(42, sampling);
    let mut counts = vec![0; WORDS.len()];
    for _ in 0..n {
        counts[processor.sample(logits)? as usize] += 1;
    }
    Ok(counts)
}

fn main() -> candle_core::Result<()> {
    // What a model might output after "The ferry left the": one score (logit) per
    // word in its vocabulary. Higher means more likely.
    let logits = [3.0f32, 2.5, 1.0, -1.0, -3.0];
    for temperature in [0.5, 1.0, 2.0] {
        let p = probabilities(&logits, temperature);
        let shown: Vec<String> = WORDS
            .iter()
            .zip(&p)
            .map(|(w, p)| format!("{w} {p:.3}"))
            .collect();
        println!("temperature {temperature}: {}", shown.join(", "));
    }

    let tensor = Tensor::new(&logits, &Device::Cpu)?;
    let ways = [
        ("argmax", Sampling::ArgMax),
        ("temperature 1", Sampling::All { temperature: 1.0 }),
        (
            "top-k 2",
            Sampling::TopK {
                k: 2,
                temperature: 1.0,
            },
        ),
        (
            "top-p 0.9",
            Sampling::TopP {
                p: 0.9,
                temperature: 1.0,
            },
        ),
    ];
    println!("1,000 draws ({}):", WORDS.join(", "));
    for (name, sampling) in ways {
        println!("  {name:>13}: {:?}", draw(sampling, &tensor, 1000)?);
    }
    Ok(())
}
