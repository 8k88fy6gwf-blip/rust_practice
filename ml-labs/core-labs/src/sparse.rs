//! Lightning-indexer style sparse attention: score every key with a small indexer,
//! keep the top-`k` keys per query, then run attention only over those keys.
//!
//! DeepSeek's DSA (DeepSeek Sparse Attention) uses a lightweight indexer to choose which
//! past tokens each query attends to, reducing long-context attention from O(N²) to O(N·k)
//! while keeping attention quality high.

use crate::attention::softmax_vec;

/// Select top-`k` indices with highest scores (ties break by lower index).
pub fn top_k_indices(scores: &[f32], k: usize) -> Vec<usize> {
    let mut order: Vec<usize> = (0..scores.len()).collect();
    order.sort_by(|&a, &b| {
        scores[b]
            .partial_cmp(&scores[a])
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    order.truncate(k.min(scores.len()));
    order
}

/// Sparse attention for one query sequence.
/// * `q`, `k`, `v`: `[n, d]` row-major
/// * `index_scores`: `[n, n]` indexer logits (row i scores keys 0..n)
/// * `k_select`: number of keys kept per query
/// * `causal`: restrict candidates to `j <= i`
pub fn sparse_attention(
    q: &[f32],
    k: &[f32],
    v: &[f32],
    index_scores: &[f32],
    n: usize,
    d: usize,
    k_select: usize,
    causal: bool,
) -> Vec<f32> {
    assert_eq!(q.len(), n * d);
    assert_eq!(k.len(), n * d);
    assert_eq!(v.len(), n * d);
    assert_eq!(index_scores.len(), n * n);
    let scale = 1.0 / (d as f32).sqrt();
    let mut out = vec![0.0f32; n * d];

    for i in 0..n {
        let candidates: Vec<usize> = (0..n)
            .filter(|&j| !causal || j <= i)
            .collect();
        let candidate_scores: Vec<f32> = candidates
            .iter()
            .map(|&j| index_scores[i * n + j])
            .collect();
        let chosen_local = top_k_indices(&candidate_scores, k_select);
        let chosen: Vec<usize> = chosen_local.into_iter().map(|idx| candidates[idx]).collect();

        let mut logits: Vec<f32> = chosen
            .iter()
            .map(|&j| {
                (0..d)
                    .map(|x| q[i * d + x] * k[j * d + x])
                    .sum::<f32>()
                    * scale
            })
            .collect();
        let probs = softmax_vec(&logits);
        for (p, &j) in probs.iter().zip(&chosen) {
            for x in 0..d {
                out[i * d + x] += p * v[j * d + x];
            }
        }
        let _ = &mut logits;
    }
    out
}

/// Approximate FLOP ratio of sparse vs dense causal attention for a sequence of `n` tokens
/// attending to `k` keys. Dense causal ≈ n²/2 key comparisons; sparse ≈ n·k.
pub fn compute_ratio(n: usize, k: usize) -> f64 {
    let dense = (n as f64) * (n as f64) / 2.0;
    let sparse = (n as f64) * (k.min(n) as f64);
    if dense == 0.0 {
        1.0
    } else {
        sparse / dense
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attention::naive_attention;
    use crate::rng::Rng;

    #[test]
    fn top_k_indices_orders_descending_with_tie_break() {
        let scores = [0.1f32, 0.9, 0.5, 0.9, 0.2];
        assert_eq!(top_k_indices(&scores, 2), vec![1, 3]);
        assert_eq!(top_k_indices(&scores, 10).len(), 5);
    }

    #[test]
    fn full_selection_matches_dense_attention() {
        let mut rng = Rng::new(3);
        let (n, d) = (12usize, 4usize);
        let q: Vec<f32> = (0..n * d).map(|_| rng.normal()).collect();
        let k: Vec<f32> = (0..n * d).map(|_| rng.normal()).collect();
        let v: Vec<f32> = (0..n * d).map(|_| rng.normal()).collect();
        let index_scores: Vec<f32> = (0..n * n).map(|_| rng.normal()).collect();
        for causal in [false, true] {
            let dense = naive_attention(&q, &k, &v, n, d, causal);
            let sparse = sparse_attention(&q, &k, &v, &index_scores, n, d, n, causal);
            for (a, b) in dense.iter().zip(&sparse) {
                assert!((a - b).abs() < 1e-5, "causal={causal}: {a} vs {b}");
            }
        }
    }

    #[test]
    fn selecting_one_key_returns_its_value() {
        let n = 3usize;
        let d = 2usize;
        let q = vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        let k = vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        let v = vec![1.0, 0.0, 2.0, 0.0, 3.0, 0.0];
        // For every query, the indexer thinks key 2 is best.
        let mut scores = vec![0.0f32; n * n];
        for i in 0..n {
            scores[i * n + 2] = 10.0;
        }
        let out = sparse_attention(&q, &k, &v, &scores, n, d, 1, false);
        for i in 0..n {
            assert!((out[i * d] - 3.0).abs() < 1e-5);
        }
    }

    #[test]
    fn compute_ratio_is_smaller_for_sparse() {
        // n=4096, k=256: sparse is 1/8 of dense causal work.
        let ratio = compute_ratio(4096, 256);
        assert!((ratio - 0.125).abs() < 1e-9);
        assert_eq!(compute_ratio(0, 10), 1.0);
    }
}
