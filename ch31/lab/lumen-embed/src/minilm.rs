//! The all-MiniLM-L6-v2 sentence model, run on the CPU with Candle.

use std::path::PathBuf;

use candle_core::{Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::bert::{BertModel, Config, DTYPE};
use hf_hub::{HFClientSync, HFError};
use lumen_vector::Vector;
use tokenizers::{PaddingParams, Tokenizer, TruncationParams};

use crate::{EmbedError, Embedder};

const OWNER: &str = "sentence-transformers";
const NAME: &str = "all-MiniLM-L6-v2";
/// The model was trained on passages of up to 256 tokens; longer input is cut.
const MAX_TOKENS: usize = 256;
/// How many passages go through the model at once. Larger batches use more
/// memory; smaller ones waste time on overhead.
const BATCH: usize = 32;

/// A sentence model that maps text to 384 numbers.
pub struct MiniLm {
    model: BertModel,
    tokenizer: Tokenizer,
    device: Device,
}

impl MiniLm {
    /// Loads the model, downloading its three files into the Hugging Face
    /// cache the first time.
    pub fn load() -> Result<MiniLm, EmbedError> {
        let client = HFClientSync::new()?;
        let repo = client.model(OWNER, NAME);
        // The cache first, so that once the files are there, loading never
        // touches the network; the Hub only if a file is missing.
        let fetch = |file: &str| -> Result<PathBuf, HFError> {
            match repo
                .download_file()
                .filename(file)
                .local_files_only(true)
                .send()
            {
                Err(HFError::LocalEntryNotFound { .. }) => {
                    repo.download_file().filename(file).send()
                }
                found => found,
            }
        };
        let config: Config =
            serde_json::from_str(&std::fs::read_to_string(fetch("config.json")?)?)?;
        let mut tokenizer = Tokenizer::from_file(fetch("tokenizer.json")?)?;
        tokenizer.with_padding(Some(PaddingParams::default()));
        tokenizer.with_truncation(Some(TruncationParams {
            max_length: MAX_TOKENS,
            ..TruncationParams::default()
        }))?;
        let weights = fetch("model.safetensors")?;
        let device = Device::Cpu;
        // SAFETY: the file is in the model cache and nothing writes to it
        // while it is mapped.
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[weights], DTYPE, &device)? };
        let model = BertModel::load(vb, &config)?;
        Ok(MiniLm {
            model,
            tokenizer,
            device,
        })
    }

    fn embed_batch(&self, texts: &[&str]) -> Result<Vec<Vector>, EmbedError> {
        let encodings = self.tokenizer.encode_batch(texts.to_vec(), true)?;
        let mut ids = Vec::new();
        let mut masks = Vec::new();
        for encoding in &encodings {
            ids.push(Tensor::new(encoding.get_ids(), &self.device)?);
            masks.push(Tensor::new(encoding.get_attention_mask(), &self.device)?);
        }
        let ids = Tensor::stack(&ids, 0)?;
        let mask = Tensor::stack(&masks, 0)?;
        let tokens = self.model.forward(&ids, &ids.zeros_like()?, Some(&mask))?;
        // The mean of each passage's token vectors, padding left out.
        let weights = mask.to_dtype(tokens.dtype())?.unsqueeze(2)?;
        let pooled = tokens
            .broadcast_mul(&weights)?
            .sum(1)?
            .broadcast_div(&weights.sum(1)?)?;
        let rows = pooled.to_vec2::<f32>()?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let vector = Vector::from(row);
                vector.normalised().unwrap_or(vector)
            })
            .collect())
    }
}

impl Embedder for MiniLm {
    fn name(&self) -> &str {
        "minilm"
    }

    fn dimensions(&self) -> usize {
        384
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Vector>, EmbedError> {
        let mut vectors = Vec::with_capacity(texts.len());
        for batch in texts.chunks(BATCH) {
            vectors.extend(self.embed_batch(batch)?);
        }
        Ok(vectors)
    }
}
