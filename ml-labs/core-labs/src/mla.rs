//! Multi-head Latent Attention (MLA) math: latent KV compression and matrix absorption.
//!
//! In MLA the KV cache stores only `c_kv` (dimension `d_c`) and the shared decoupled
//! RoPE key `k_r` (dimension `d_hr`) per token per layer. Content keys and values are
//! reconstructed from `c_kv` via `W_UK` and `W_UV`; at inference those matrices can be
//! absorbed into the query/output projections so attention runs directly on `c_kv`.

use crate::tensor::Matrix;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MlaConfig {
    pub n_h: usize,
    pub d_h: usize,
    pub d_c: usize,
    pub d_hr: usize,
}

impl MlaConfig {
    /// Elements cached per token per layer: compressed latent + decoupled RoPE key.
    pub fn cached_elements_per_token(&self) -> usize {
        self.d_c + self.d_hr
    }

    /// Elements per token per layer for standard MHA (K and V for every head).
    pub fn mha_elements_per_token(&self) -> usize {
        2 * self.n_h * self.d_h
    }

    /// Fraction of the MHA cache eliminated by MLA (e.g. 0.982 for typical V2 dims).
    pub fn cache_reduction_ratio(&self) -> f64 {
        1.0 - self.cached_elements_per_token() as f64 / self.mha_elements_per_token() as f64
    }

    /// KV-cache bytes for `layers` layers and `tokens` tokens (per single sequence).
    pub fn cache_bytes(&self, layers: usize, tokens: usize, bytes_per_elem: usize) -> usize {
        layers * tokens * self.cached_elements_per_token() * bytes_per_elem
    }
}

/// Attention weights for one head computed the naive way: reconstruct
/// `k_j = W_UK c_j` (d_h × d_c times latent) and score `q_c · k_j + q_r · k_r[j]`.
pub fn head_weights_naive(
    q_c: &[f32],
    q_r: &[f32],
    c_kv: &[Vec<f32>],
    k_r: &[Vec<f32>],
    w_uk: &Matrix,
    scale: f32,
) -> Vec<f32> {
    let d_c = c_kv[0].len();
    let d_h = q_c.len();
    assert_eq!(w_uk.rows, d_h);
    assert_eq!(w_uk.cols, d_c);
    let mut scores = Vec::with_capacity(c_kv.len());
    for (c, kr) in c_kv.iter().zip(k_r) {
        let mut score = 0.0f32;
        for r in 0..d_h {
            let mut k_val = 0.0f32;
            for x in 0..d_c {
                k_val += w_uk.get(r, x) * c[x];
            }
            score += q_c[r] * k_val;
        }
        score += q_r.iter().zip(kr).map(|(a, b)| a * b).sum::<f32>();
        scores.push(score * scale);
    }
    crate::attention::softmax_vec(&scores)
}

/// Attention weights using absorption: precompute `q_abs = W_UK^T q_c` (dimension d_c),
/// then score directly against the cached latent `q_abs · c_j + q_r · k_r[j]`.
pub fn head_weights_absorbed(
    q_c: &[f32],
    q_r: &[f32],
    c_kv: &[Vec<f32>],
    k_r: &[Vec<f32>],
    w_uk: &Matrix,
    scale: f32,
) -> Vec<f32> {
    let d_c = w_uk.cols;
    let q_abs: Vec<f32> = (0..d_c)
        .map(|x| (0..w_uk.rows).map(|r| w_uk.get(r, x) * q_c[r]).sum())
        .collect();
    let mut scores = Vec::with_capacity(c_kv.len());
    for (c, kr) in c_kv.iter().zip(k_r) {
        let content: f32 = q_abs.iter().zip(c).map(|(a, b)| a * b).sum();
        let rope: f32 = q_r.iter().zip(kr).map(|(a, b)| a * b).sum();
        scores.push((content + rope) * scale);
    }
    crate::attention::softmax_vec(&scores)
}

/// Combine latent values via attention weights then project with W_UV: `W_UV (Σ p_j c_j)`.
pub fn output_absorbed(weights: &[f32], c_kv: &[Vec<f32>], w_uv: &Matrix) -> Vec<f32> {
    let d_c = w_uv.cols;
    let mut latent = vec![0.0f32; d_c];
    for (p, c) in weights.iter().zip(c_kv) {
        for x in 0..d_c {
            latent[x] += p * c[x];
        }
    }
    w_uv.matmul(&Matrix::from_vec(latent, w_uv.cols, 1)).data
}

/// Naive: reconstruct `v_j = W_UV c_j` for each position, weight, then sum.
pub fn output_naive(weights: &[f32], c_kv: &[Vec<f32>], w_uv: &Matrix) -> Vec<f32> {
    let mut out = vec![0.0f32; w_uv.rows];
    for (p, c) in weights.iter().zip(c_kv) {
        let v = w_uv.matmul(&Matrix::from_vec(c.clone(), w_uv.cols, 1)).data;
        for (o, &val) in out.iter_mut().zip(&v) {
            *o += p * val;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    fn random_matrix(rng: &mut Rng, rows: usize, cols: usize) -> Matrix {
        Matrix::from_fn(rows, cols, |_, _| rng.normal() * 0.2)
    }

    #[test]
    fn cache_size_and_reduction_for_v2_shape() {
        let cfg = MlaConfig {
            n_h: 128,
            d_h: 128,
            d_c: 512,
            d_hr: 64,
        };
        assert_eq!(cfg.mha_elements_per_token(), 32_768);
        assert_eq!(cfg.cached_elements_per_token(), 576);
        let reduction = cfg.cache_reduction_ratio();
        assert!(reduction > 0.98 && reduction < 0.983, "reduction={reduction}");
        // 4K-token sequence, fp16, 60 layers -> a few hundred MB instead of >15 GB.
        let bytes = cfg.cache_bytes(60, 4096, 2);
        // 60 * 4096 * 576 * 2 = 283,115,520 bytes (~270 MiB)
        assert_eq!(bytes, 283_115_520);
    }

    #[test]
    fn absorption_matches_reconstruction_within_tolerance() {
        let mut rng = Rng::new(7);
        let cfg = MlaConfig {
            n_h: 3,
            d_h: 8,
            d_c: 12,
            d_hr: 4,
        };
        let w_uk = random_matrix(&mut rng, cfg.d_h, cfg.d_c);
        let w_uv = random_matrix(&mut rng, cfg.d_h, cfg.d_c);
        let positions = 17usize;
        let c_kv: Vec<Vec<f32>> = (0..positions)
            .map(|_| (0..cfg.d_c).map(|_| rng.normal()).collect())
            .collect();
        let k_r: Vec<Vec<f32>> = (0..positions)
            .map(|p| (0..cfg.d_hr).map(|i| (p as f32 * 0.1 + i as f32).sin()).collect())
            .collect();
        let q_c: Vec<f32> = (0..cfg.d_h).map(|_| rng.normal()).collect();
        let q_r: Vec<f32> = (0..cfg.d_hr).map(|_| rng.normal()).collect();
        let scale = 1.0 / ((cfg.d_h + cfg.d_hr) as f32).sqrt();

        let w_naive = head_weights_naive(&q_c, &q_r, &c_kv, &k_r, &w_uk, scale);
        let w_abs = head_weights_absorbed(&q_c, &q_r, &c_kv, &k_r, &w_uk, scale);
        for (a, b) in w_naive.iter().zip(&w_abs) {
            assert!((a - b).abs() < 1e-5, "{a} vs {b}");
        }

        let out_naive = output_naive(&w_naive, &c_kv, &w_uv);
        let out_abs = output_absorbed(&w_abs, &c_kv, &w_uv);
        for (a, b) in out_naive.iter().zip(&out_abs) {
            assert!((a - b).abs() < 1e-4, "{a} vs {b}");
        }
        let sum: f32 = w_abs.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
    }
}
