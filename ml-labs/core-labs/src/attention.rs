//! Scaled dot-product attention: naive O(N²) materialization vs. online-softmax tiling.
//!
//! Inputs are single-head, row-major `[n, d]` flattened vectors. The flash/online
//! variant never stores the N×N score matrix: it streams key blocks while maintaining
//! running max `m`, denominator `l`, and rescaled output accumulator `acc`.

use crate::tensor::softmax_in_place;

pub fn softmax_vec(logits: &[f32]) -> Vec<f32> {
    let mut out = logits.to_vec();
    softmax_in_place(&mut out);
    out
}

/// Reference attention. `q`, `k`, `v` are `[n, d]` row-major.
pub fn naive_attention(q: &[f32], k: &[f32], v: &[f32], n: usize, d: usize, causal: bool) -> Vec<f32> {
    assert_eq!(q.len(), n * d);
    assert_eq!(k.len(), n * d);
    assert_eq!(v.len(), n * d);
    let scale = 1.0 / (d as f32).sqrt();
    let mut out = vec![0.0f32; n * d];

    for i in 0..n {
        let mut logits = vec![f32::NEG_INFINITY; n];
        for j in 0..n {
            if causal && j > i {
                continue;
            }
            let mut dot = 0.0f32;
            for x in 0..d {
                dot += q[i * d + x] * k[j * d + x];
            }
            logits[j] = dot * scale;
        }
        let probs = softmax_vec(&logits);
        for j in 0..n {
            let p = probs[j];
            if p == 0.0 {
                continue;
            }
            for x in 0..d {
                out[i * d + x] += p * v[j * d + x];
            }
        }
    }
    out
}

/// Online-softmax attention over K/V blocks, never materializing the score matrix.
///
/// `block_q` is accepted for API parity with tiled implementations (rows are processed
/// independently), and `block_k` controls the K/V streaming block size.
pub fn flash_attention_forward(
    q: &[f32],
    k: &[f32],
    v: &[f32],
    n: usize,
    d: usize,
    block_q: usize,
    block_k: usize,
    causal: bool,
) -> Vec<f32> {
    assert_eq!(q.len(), n * d);
    assert_eq!(k.len(), n * d);
    assert_eq!(v.len(), n * d);
    let block_q = block_q.max(1);
    let block_k = block_k.max(1);
    let scale = 1.0 / (d as f32).sqrt();
    let mut out = vec![0.0f32; n * d];

    for q_start in (0..n).step_by(block_q) {
        let q_end = (q_start + block_q).min(n);
        for i in q_start..q_end {
            // Running state for query row i.
            let mut m = f32::NEG_INFINITY;
            let mut l = 0.0f32;
            let mut acc = vec![0.0f32; d];

            let max_key = if causal { i } else { n - 1 };
            let mut j_start = 0usize;
            while j_start <= max_key {
                let j_end = (j_start + block_k - 1).min(max_key);
                for j in j_start..=j_end {
                    let mut dot = 0.0f32;
                    for x in 0..d {
                        dot += q[i * d + x] * k[j * d + x];
                    }
                    let score = dot * scale;
                    if score > m {
                        let correction = if m == f32::NEG_INFINITY {
                            0.0
                        } else {
                            (m - score).exp()
                        };
                        l *= correction;
                        for a in acc.iter_mut() {
                            *a *= correction;
                        }
                        m = score;
                    }
                    let p = (score - m).exp();
                    l += p;
                    for x in 0..d {
                        acc[x] += p * v[j * d + x];
                    }
                }
                j_start += block_k;
            }
            if l > 0.0 {
                for x in 0..d {
                    out[i * d + x] = acc[x] / l;
                }
            }
        }
    }
    out
}

/// KV-cache bytes for a given model shape.
pub fn kv_cache_bytes(
    layers: usize,
    tokens: usize,
    n_kv_heads: usize,
    head_dim: usize,
    bytes_per_elem: usize,
) -> usize {
    2 * layers * tokens * n_kv_heads * head_dim * bytes_per_elem
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn random_vec(rng: &mut Rng, n: usize) -> Vec<f32> {
        (0..n).map(|_| rng.normal()).collect()
    }

    #[test]
    fn flash_matches_naive_with_tiling() {
        let mut rng = Rng::new(99);
        let (n, d) = (29usize, 8usize);
        let q = random_vec(&mut rng, n * d);
        let k = random_vec(&mut rng, n * d);
        let v = random_vec(&mut rng, n * d);
        for causal in [false, true] {
            let expected = naive_attention(&q, &k, &v, n, d, causal);
            for (bq, bk) in [(1usize, 1usize), (4, 7), (8, 16), (29, 29)] {
                let actual = flash_attention_forward(&q, &k, &v, n, d, bq, bk, causal);
                for (a, e) in actual.iter().zip(&expected) {
                    assert!((a - e).abs() < 2e-5, "causal={causal} bq={bq} bk={bk}: {a} vs {e}");
                }
            }
        }
    }

    #[test]
    fn causal_attention_ignores_future_tokens() {
        let n = 4usize;
        let d = 2usize;
        let q = vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        let k = vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
        let v = vec![10.0, 0.0, 20.0, 0.0, 30.0, 0.0, 40.0, 0.0];
        let out = naive_attention(&q, &k, &v, n, d, true);
        // First token can only attend to itself.
        assert!((out[0] - 10.0).abs() < 1e-5);
        // Last token averages all four values.
        assert!((out[6] - 25.0).abs() < 1e-4);
    }

    #[test]
    fn kv_cache_formula() {
        // 32 layers, 4096 tokens, 8 KV heads, head_dim 128, fp16 (2 bytes)
        let bytes = kv_cache_bytes(32, 4096, 8, 128, 2);
        assert_eq!(bytes, 2 * 32 * 4096 * 8 * 128 * 2);
        assert_eq!(bytes / (1024 * 1024), 512);
    }
}
