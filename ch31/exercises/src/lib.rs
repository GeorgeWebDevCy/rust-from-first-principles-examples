//! Chapter 31 exercises: worked answers, checked by the tests at the bottom.
//! They use plain slices and vectors, so each step a model library hides is
//! written out.

/// Exercise 1 (★): probabilities from logits at a temperature. The largest
/// logit is subtracted first, so `exp` never overflows; that changes nothing,
/// because softmax ignores a shift that is the same for every value.
///
/// # Panics
///
/// If `temperature` is not greater than zero.
pub fn softmax(logits: &[f32], temperature: f32) -> Vec<f32> {
    assert!(temperature > 0.0, "the temperature must be greater than 0");
    let largest = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits
        .iter()
        .map(|&x| ((x - largest) / temperature).exp())
        .collect();
    let total: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / total).collect()
}

/// Exercise 2 (★★): the positions nucleus (top-p) sampling keeps: the most
/// likely tokens, in order, until their probabilities add up to at least `p`.
/// The token that crosses the line is kept, so at least one always is.
pub fn top_p(probabilities: &[f32], p: f32) -> Vec<usize> {
    let mut order: Vec<usize> = (0..probabilities.len()).collect();
    // Most likely first; equal probabilities keep their original order.
    order.sort_by(|&a, &b| probabilities[b].total_cmp(&probabilities[a]));
    let mut kept = Vec::new();
    let mut total = 0.0;
    for position in order {
        kept.push(position);
        total += probabilities[position];
        if total >= p {
            break;
        }
    }
    kept
}

/// Exercise 3 (★★): the mean of the token vectors whose mask is 1: one vector
/// for a whole sentence, with padding left out. `None` if no token counts.
pub fn mean_pool(tokens: &[Vec<f32>], mask: &[u32]) -> Option<Vec<f32>> {
    let width = tokens.first()?.len();
    let mut sum = vec![0.0; width];
    let mut count = 0;
    for (token, &keep) in tokens.iter().zip(mask) {
        if keep == 1 {
            for (total, value) in sum.iter_mut().zip(token) {
                *total += value;
            }
            count += 1;
        }
    }
    if count == 0 {
        return None;
    }
    Some(sum.into_iter().map(|total| total / count as f32).collect())
}

/// Exercise 4 (★★★): single-head scaled dot-product attention over plain
/// rows. Each output row mixes the value rows, weighted by the softmax of the
/// query's dot products with every key, divided by the square root of the
/// width. With `causal`, position i only looks at positions 0..=i.
pub fn attention(
    queries: &[Vec<f32>],
    keys: &[Vec<f32>],
    values: &[Vec<f32>],
    causal: bool,
) -> Vec<Vec<f32>> {
    let width = values.first().map_or(0, Vec::len);
    let scale = (queries.first().map_or(1, Vec::len) as f32).sqrt();
    queries
        .iter()
        .enumerate()
        .map(|(i, query)| {
            let visible = if causal { i + 1 } else { keys.len() };
            let scores: Vec<f32> = keys[..visible]
                .iter()
                .map(|key| dot(query, key) / scale)
                .collect();
            let weights = softmax(&scores, 1.0);
            let mut row = vec![0.0; width];
            for (weight, value) in weights.iter().zip(values) {
                for (out, v) in row.iter_mut().zip(value) {
                    *out += weight * v;
                }
            }
            row
        })
        .collect()
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Exercise 5 (★★): the `k` vectors closest in direction to `query`, as
/// (position, cosine similarity), most similar first; ties go to the earlier
/// position. Zero vectors are similar to nothing and left out.
pub fn nearest(query: &[f32], vectors: &[Vec<f32>], k: usize) -> Vec<(usize, f32)> {
    let norm = |v: &[f32]| dot(v, v).sqrt();
    let query_norm = norm(query);
    if query_norm == 0.0 {
        return Vec::new();
    }
    let mut scored: Vec<(usize, f32)> = vectors
        .iter()
        .enumerate()
        .filter(|(_, v)| norm(v) > 0.0)
        .map(|(i, v)| (i, dot(query, v) / (query_norm * norm(v))))
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    scored.truncate(k);
    scored
}

/// Exercise 6 (★): the bytes a key-value cache needs: for every layer and
/// every token, one key and one value per key-value head, each `head_width`
/// numbers of `bytes_per_number` bytes. `None` on overflow.
pub fn kv_cache_bytes(
    layers: usize,
    kv_heads: usize,
    head_width: usize,
    tokens: usize,
    bytes_per_number: usize,
) -> Option<usize> {
    [layers, kv_heads, head_width, tokens, bytes_per_number]
        .into_iter()
        .try_fold(2usize, usize::checked_mul)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f32], b: &[f32]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-5)
    }

    #[test]
    fn softmax_sums_to_one_and_sharpens_when_cold() {
        let warm = softmax(&[2.0, 1.0, 0.0], 1.0);
        assert!((warm.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        assert!(close(&warm, &[0.665_241, 0.244_728_5, 0.090_030_57]));
        let cold = softmax(&[2.0, 1.0, 0.0], 0.1);
        assert!(cold[0] > 0.99);
        // Huge logits don't overflow.
        assert!(close(&softmax(&[1000.0, 1000.0], 1.0), &[0.5, 0.5]));
    }

    #[test]
    fn top_p_keeps_the_token_that_crosses_the_line() {
        let probabilities = [0.1, 0.5, 0.3, 0.1];
        assert_eq!(top_p(&probabilities, 0.5), [1]);
        assert_eq!(top_p(&probabilities, 0.6), [1, 2]);
        assert_eq!(top_p(&probabilities, 0.95), [1, 2, 0, 3]);
        assert_eq!(top_p(&probabilities, 0.0), [1]);
    }

    #[test]
    fn mean_pool_ignores_padding() {
        let tokens = [vec![1.0, 2.0], vec![3.0, 4.0], vec![99.0, 99.0]];
        assert_eq!(mean_pool(&tokens, &[1, 1, 0]), Some(vec![2.0, 3.0]));
        assert_eq!(mean_pool(&tokens, &[0, 0, 0]), None);
        assert_eq!(mean_pool(&[], &[]), None);
    }

    #[test]
    fn causal_attention_cannot_see_the_future() {
        let rows = vec![vec![1.0, 0.0], vec![0.0, 1.0], vec![1.0, 1.0]];
        let values = vec![vec![10.0], vec![20.0], vec![30.0]];
        let causal = attention(&rows, &rows, &values, true);
        // The first position sees only itself.
        assert!(close(&causal[0], &[10.0]));
        let open = attention(&rows, &rows, &values, false);
        // Without the mask it mixes in later values too.
        assert!(open[0][0] > 10.0);
        // Changing a later value never changes an earlier causal output.
        let changed = vec![vec![10.0], vec![20.0], vec![-500.0]];
        let again = attention(&rows, &rows, &changed, true);
        assert!(close(&again[0], &causal[0]) && close(&again[1], &causal[1]));
    }

    #[test]
    fn nearest_orders_by_direction_not_length() {
        let vectors = vec![
            vec![0.0, 1.0],
            vec![10.0, 0.0],
            vec![0.0, 0.0],
            vec![1.0, 1.0],
            vec![2.0, 0.0],
        ];
        let found = nearest(&[1.0, 0.0], &vectors, 3);
        let positions: Vec<usize> = found.iter().map(|&(i, _)| i).collect();
        assert_eq!(positions, [1, 4, 3]);
        assert!((found[2].1 - std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
        assert!(nearest(&[0.0, 0.0], &vectors, 3).is_empty());
    }

    #[test]
    fn kv_cache_for_a_small_model() {
        // 24 layers, 2 key-value heads of width 64, 32,768 tokens, 16-bit numbers.
        assert_eq!(kv_cache_bytes(24, 2, 64, 32_768, 2), Some(402_653_184));
        assert_eq!(kv_cache_bytes(usize::MAX, 2, 1, 1, 1), None);
    }
}
