// The model writes each new token's keys and values into its cache, so
// running it needs a mutable borrow.
use candle_core::{Result, Tensor};
use candle_transformers::models::quantized_qwen2::ModelWeights;

fn next_logits(model: &ModelWeights, input: &Tensor) -> Result<Tensor> {
    model.forward(input, 0)
}

fn main() {
    let _ = next_logits;
}
