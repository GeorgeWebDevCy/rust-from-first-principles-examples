//! Candle: the attention step of a transformer, computed by hand on four tokens.
use candle_core::{D, DType, Device, Tensor};
use candle_nn::ops::softmax_last_dim;

/// Rows of a 2-D tensor, rounded for printing.
fn rows(tensor: &Tensor) -> candle_core::Result<Vec<Vec<f32>>> {
    let rows = tensor.to_vec2::<f32>()?;
    Ok(rows
        .into_iter()
        .map(|row| {
            row.into_iter()
                .map(|x| (x * 100.0).round() / 100.0)
                .collect()
        })
        .collect())
}

/// Scaled dot-product attention: each query's weights over the keys, and the
/// weighted sum of the values. With `causal`, a token sees only itself and the
/// tokens before it.
fn attention(
    q: &Tensor,
    k: &Tensor,
    v: &Tensor,
    causal: bool,
) -> candle_core::Result<(Tensor, Tensor)> {
    let size = q.dim(D::Minus1)? as f64;
    // One score per (query, key) pair: how well they match.
    let mut scores = (q.matmul(&k.t()?)? / size.sqrt())?;
    if causal {
        let n = scores.dim(0)?;
        // 1 on and below the diagonal: the positions a token may look at.
        let allowed = Tensor::tril2(n, DType::U8, q.device())?;
        let hidden = Tensor::full(f32::NEG_INFINITY, (n, n), q.device())?;
        scores = allowed.where_cond(&scores, &hidden)?;
    }
    // Each row of scores becomes weights that add up to 1.
    let weights = softmax_last_dim(&scores)?;
    let output = weights.matmul(v)?;
    Ok((weights, output))
}

fn main() -> candle_core::Result<()> {
    let device = Device::Cpu;
    let tokens = ["the", "ferry", "left", "harbour"];
    // Each token's embedding: a vector of 4 numbers. In a real model these are
    // learned, and have hundreds or thousands of dimensions.
    let x = Tensor::new(
        &[
            [0.1f32, 0.0, 0.2, 0.1],
            [0.9, 0.1, 0.0, 0.8],
            [0.0, 0.9, 0.7, 0.1],
            [0.8, 0.0, 0.1, 0.9],
        ],
        &device,
    )?;
    // Learned projections turn each embedding into a query, a key and a value.
    let w_q = Tensor::new(
        &[
            [1.0f32, 0.0, 0.0, 0.5],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.5, 0.0, 0.0, 1.0],
        ],
        &device,
    )?;
    let w_k = w_q.clone();
    let w_v = Tensor::eye(4, DType::F32, &device)?;
    let (q, k, v) = (x.matmul(&w_q)?, x.matmul(&w_k)?, x.matmul(&w_v)?);
    println!("shapes: x {:?}, q {:?}", x.dims(), q.dims());

    let (weights, output) = attention(&q, &k, &v, false)?;
    println!("attention weights (each row adds up to 1):");
    for (token, row) in tokens.iter().zip(rows(&weights)?) {
        println!("  {token:>7}: {row:?}");
    }
    println!("output for \"harbour\": {:?}", rows(&output)?[3]);

    let (weights, _) = attention(&q, &k, &v, true)?;
    println!("with a causal mask, no token sees later ones:");
    for (token, row) in tokens.iter().zip(rows(&weights)?) {
        println!("  {token:>7}: {row:?}");
    }
    Ok(())
}
