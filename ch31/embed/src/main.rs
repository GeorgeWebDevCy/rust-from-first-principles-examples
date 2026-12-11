//! Turns sentences into vectors with a small sentence-embedding model and
//! compares them. The first run downloads about 90 MB from the Hugging Face
//! Hub into its cache; later runs read the cached files.

use std::error::Error;
use std::path::PathBuf;
use std::time::Instant;

use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config, DTYPE};
use hf_hub::HFClientSync;
use tokenizers::{PaddingParams, Tokenizer};

const MODEL: (&str, &str) = ("sentence-transformers", "all-MiniLM-L6-v2");

/// Returns the local path of one file of the model, downloading it once.
fn fetch(file: &str) -> Result<PathBuf, Box<dyn Error + Send + Sync>> {
    let client = HFClientSync::new()?;
    let path = client
        .model(MODEL.0, MODEL.1)
        .download_file()
        .filename(file)
        .send()?;
    Ok(path)
}

/// Averages the token vectors of each sentence, skipping padding.
/// `tokens` is (sentences, positions, width); `mask` is (sentences, positions).
fn mean_pool(tokens: &Tensor, mask: &Tensor) -> candle_core::Result<Tensor> {
    let mask = mask.to_dtype(tokens.dtype())?.unsqueeze(2)?;
    let summed = tokens.broadcast_mul(&mask)?.sum(1)?;
    let counts = mask.sum(1)?;
    summed.broadcast_div(&counts)
}

/// Scales every row to length 1, so a dot product is a cosine similarity.
fn normalise(rows: &Tensor) -> candle_core::Result<Tensor> {
    let lengths = rows.sqr()?.sum_keepdim(1)?.sqrt()?;
    rows.broadcast_div(&lengths)
}

fn main() -> Result<(), Box<dyn Error + Send + Sync>> {
    let device = Device::Cpu;
    let config: Config = serde_json::from_str(&std::fs::read_to_string(fetch("config.json")?)?)?;
    let mut tokenizer = Tokenizer::from_file(fetch("tokenizer.json")?)?;
    tokenizer.with_padding(Some(PaddingParams::default()));
    let weights = fetch("model.safetensors")?;
    // SAFETY: the file is in the model cache and nothing writes to it while
    // it is mapped.
    let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[weights], DTYPE, &device)? };
    let model = BertModel::load(vb, &config)?;

    let sentences = [
        "The ferry left the harbour at dawn.",
        "A boat sailed out of the port early in the morning.",
        "The keeper lit the lamp before the storm.",
        "Cows grazed in the field behind the barn.",
    ];
    let started = Instant::now();
    let encodings = tokenizer.encode_batch(sentences.to_vec(), true)?;
    let ids: Vec<Tensor> = encodings
        .iter()
        .map(|e| Tensor::new(e.get_ids(), &device))
        .collect::<Result<_, _>>()?;
    let masks: Vec<Tensor> = encodings
        .iter()
        .map(|e| Tensor::new(e.get_attention_mask(), &device))
        .collect::<Result<_, _>>()?;
    let ids = Tensor::stack(&ids, 0)?;
    let mask = Tensor::stack(&masks, 0)?;
    let types = ids.zeros_like()?;

    let tokens = model.forward(&ids, &types, Some(&mask))?;
    let vectors = normalise(&mean_pool(&tokens, &mask)?)?;
    let similarity = vectors.matmul(&vectors.t()?)?.to_dtype(DType::F32)?;
    let elapsed = started.elapsed();

    println!("token tensor: {:?}", tokens.dims());
    println!("sentence vectors: {:?}", vectors.dims());
    for (i, row) in similarity.to_vec2::<f32>()?.iter().enumerate() {
        let cells: Vec<String> = row.iter().map(|x| format!("{x:5.2}")).collect();
        println!("{}  {}", cells.join(" "), sentences[i]);
    }
    println!("embedded {} sentences in {:.0?}", sentences.len(), elapsed);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mean_pool_skips_padding() -> candle_core::Result<()> {
        let device = Device::Cpu;
        // One sentence, three positions of width 2; the last one is padding.
        let tokens = Tensor::new(&[[[1f32, 2.], [3., 4.], [100., 100.]]], &device)?;
        let mask = Tensor::new(&[[1u32, 1, 0]], &device)?;
        let pooled = mean_pool(&tokens, &mask)?.to_vec2::<f32>()?;
        assert_eq!(pooled, vec![vec![2.0, 3.0]]);
        Ok(())
    }

    #[test]
    fn normalised_rows_have_length_one() -> candle_core::Result<()> {
        let rows = Tensor::new(&[[3f32, 4.], [0., 2.]], &Device::Cpu)?;
        let rows = normalise(&rows)?.to_vec2::<f32>()?;
        assert_eq!(rows, vec![vec![0.6, 0.8], vec![0.0, 1.0]]);
        Ok(())
    }
}
