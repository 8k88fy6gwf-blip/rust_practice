//! Stage 6 — A tiny decoder-only transformer (the GPT recipe in miniature).
//!
//! One block with pre-RMSNorm, causal self-attention, residual add, SwiGLU MLP,
//! and a tied-style LM head. Weights are deterministic pseudo-random so tests can
//! verify shape, finiteness, causality, and greedy generation without training.

use crate::attention::{dot, softmax};

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0xA076_1D64_78BD_642F)
    }
    fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn uniform(&mut self, scale: f64) -> f64 {
        (self.next_f64() * 2.0 - 1.0) * scale
    }
}

fn rand_matrix(rng: &mut Lcg, rows: usize, cols: usize, scale: f64) -> Vec<Vec<f64>> {
    (0..rows)
        .map(|_| (0..cols).map(|_| rng.uniform(scale)).collect())
        .collect()
}

fn matvec(w: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    w.iter().map(|row| dot(row, x)).collect()
}

pub fn rms_norm(x: &[f64], gamma: &[f64], eps: f64) -> Vec<f64> {
    let mean_sq = x.iter().map(|v| v * v).sum::<f64>() / x.len().max(1) as f64;
    let inv = 1.0 / (mean_sq + eps).sqrt();
    x.iter()
        .zip(gamma)
        .map(|(v, g)| v * inv * g)
        .collect()
}

pub fn silu(x: f64) -> f64 {
    x / (1.0 + (-x).exp())
}

pub fn argmax(xs: &[f64]) -> usize {
    let mut best = 0usize;
    for i in 1..xs.len() {
        if xs[i] > xs[best] {
            best = i;
        }
    }
    best
}

/// Average negative log-likelihood for one target token.
pub fn cross_entropy(logits: &[f64], target: usize) -> f64 {
    assert!(target < logits.len());
    let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let log_sum_exp = max + logits.iter().map(|&x| (x - max).exp()).sum::<f64>().ln();
    log_sum_exp - logits[target]
}

#[derive(Debug, Clone)]
pub struct TinyGpt {
    pub vocab: usize,
    pub dim: usize,
    pub max_seq: usize,
    tok_emb: Vec<Vec<f64>>,
    pos_emb: Vec<Vec<f64>>,
    wq: Vec<Vec<f64>>,
    wk: Vec<Vec<f64>>,
    wv: Vec<Vec<f64>>,
    wo: Vec<Vec<f64>>,
    w_gate: Vec<Vec<f64>>,
    w_up: Vec<Vec<f64>>,
    w_down: Vec<Vec<f64>>,
    gamma: Vec<f64>,
    lm_head: Vec<Vec<f64>>,
}

impl TinyGpt {
    pub fn new(vocab: usize, dim: usize, max_seq: usize, seed: u64) -> Self {
        assert!(vocab > 0 && dim > 0 && max_seq > 0);
        let mut rng = Lcg::new(seed);
        let hidden = dim * 2;
        let s = 0.25 / (dim as f64).sqrt().max(0.25);
        Self {
            vocab,
            dim,
            max_seq,
            tok_emb: rand_matrix(&mut rng, vocab, dim, s),
            pos_emb: rand_matrix(&mut rng, max_seq, dim, s),
            wq: rand_matrix(&mut rng, dim, dim, s),
            wk: rand_matrix(&mut rng, dim, dim, s),
            wv: rand_matrix(&mut rng, dim, dim, s),
            wo: rand_matrix(&mut rng, dim, dim, s),
            w_gate: rand_matrix(&mut rng, hidden, dim, s),
            w_up: rand_matrix(&mut rng, hidden, dim, s),
            w_down: rand_matrix(&mut rng, dim, hidden, s),
            gamma: vec![1.0; dim],
            lm_head: rand_matrix(&mut rng, vocab, dim, s),
        }
    }

    fn hidden(&self) -> usize {
        self.dim * 2
    }

    /// Forward pass over a token prefix, returning `seq_len × vocab` logits.
    pub fn forward(&self, tokens: &[usize]) -> Vec<Vec<f64>> {
        let n = tokens.len();
        assert!(n > 0 && n <= self.max_seq, "sequence length out of range");
        assert!(tokens.iter().all(|&t| t < self.vocab));
        let dim = self.dim;

        // Token + learned positional embeddings.
        let mut x: Vec<Vec<f64>> = tokens
            .iter()
            .enumerate()
            .map(|(pos, &tok)| {
                (0..dim)
                    .map(|d| self.tok_emb[tok][d] + self.pos_emb[pos][d])
                    .collect()
            })
            .collect();

        // Projections from pre-norm hidden states.
        let norms: Vec<Vec<f64>> = x
            .iter()
            .map(|row| rms_norm(row, &self.gamma, 1e-5))
            .collect();
        let qs: Vec<Vec<f64>> = norms.iter().map(|row| matvec(&self.wq, row)).collect();
        let ks: Vec<Vec<f64>> = norms.iter().map(|row| matvec(&self.wk, row)).collect();
        let vs: Vec<Vec<f64>> = norms.iter().map(|row| matvec(&self.wv, row)).collect();
        let scale = 1.0 / (dim as f64).sqrt();

        // Causal self-attention + residual.
        for i in 0..n {
            let mut scores = vec![f64::NEG_INFINITY; n];
            for j in 0..=i {
                scores[j] = dot(&qs[i], &ks[j]) * scale;
            }
            let weights = softmax(&scores);
            let mut attn = vec![0.0; dim];
            for j in 0..=i {
                for d in 0..dim {
                    attn[d] += weights[j] * vs[j][d];
                }
            }
            let proj = matvec(&self.wo, &attn);
            for d in 0..dim {
                x[i][d] += proj[d];
            }
        }

        // SwiGLU MLP + residual.
        let hidden = self.hidden();
        for i in 0..n {
            let norm = rms_norm(&x[i], &self.gamma, 1e-5);
            let gate = matvec(&self.w_gate, &norm);
            let up = matvec(&self.w_up, &norm);
            let mut act = vec![0.0; hidden];
            for h in 0..hidden {
                act[h] = silu(gate[h]) * up[h];
            }
            let down = matvec(&self.w_down, &act);
            for d in 0..dim {
                x[i][d] += down[d];
            }
        }

        // Final norm + vocab projection.
        x.iter()
            .map(|row| {
                let norm = rms_norm(row, &self.gamma, 1e-5);
                matvec(&self.lm_head, &norm)
            })
            .collect()
    }

    /// Greedy autoregressive decoding: append `steps` argmax tokens.
    pub fn generate_greedy(&self, prompt: &[usize], steps: usize) -> Vec<usize> {
        let mut tokens = if prompt.is_empty() { vec![0] } else { prompt.to_vec() };
        assert!(tokens.iter().all(|&t| t < self.vocab));
        for _ in 0..steps {
            let start = tokens.len().saturating_sub(self.max_seq);
            let logits = self.forward(&tokens[start..]);
            let next = argmax(logits.last().unwrap());
            tokens.push(next);
        }
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forward_shapes_and_values_are_finite() {
        let model = TinyGpt::new(6, 8, 16, 1);
        let logits = model.forward(&[0, 1, 2, 3]);
        assert_eq!(logits.len(), 4);
        assert!(logits.iter().all(|row| row.len() == 6));
        assert!(logits
            .iter()
            .flatten()
            .all(|v| v.is_finite()));
    }

    #[test]
    fn future_tokens_cannot_influence_earlier_logits() {
        let model = TinyGpt::new(6, 8, 16, 2);
        let a = model.forward(&[1, 2, 3]);
        let b = model.forward(&[1, 2, 5]);
        // The last token changed, but positions 0 and 1 are strictly causal.
        for pos in 0..2 {
            for d in 0..6 {
                assert!(
                    (a[pos][d] - b[pos][d]).abs() < 1e-12,
                    "causality leak at pos {pos} dim {d}: {} vs {}",
                    a[pos][d],
                    b[pos][d]
                );
            }
        }
        // Position 2 does change when its own token changes.
        assert!((a[2][0] - b[2][0]).abs() > 1e-9);
    }

    #[test]
    fn greedy_generation_extends_prompt_deterministically() {
        let model = TinyGpt::new(6, 8, 8, 3);
        let out = model.generate_greedy(&[1, 2], 5);
        assert_eq!(out.len(), 7);
        assert_eq!(&out[..2], &[1, 2]);
        assert!(out.iter().all(|&t| t < 6));
        let again = model.generate_greedy(&[1, 2], 5);
        assert_eq!(out, again);

        // Prompt longer than max_seq is truncated for the context window.
        let long_prompt: Vec<usize> = (0..12).map(|i| i % 6).collect();
        let generated = model.generate_greedy(&long_prompt, 1);
        assert_eq!(generated.len(), 13);
        assert_eq!(&generated[..12], long_prompt.as_slice());
    }

    #[test]
    fn cross_entropy_and_rms_norm_have_expected_properties() {
        let uniform = vec![0.0f64; 5];
        assert!((cross_entropy(&uniform, 2) - 5f64.ln()).abs() < 1e-12);
        let peaked = vec![10.0, 0.0, 0.0];
        assert!(cross_entropy(&peaked, 0) < cross_entropy(&peaked, 1));
        assert!(cross_entropy(&peaked, 0) >= 0.0);

        let x = vec![3.0f64, 4.0];
        let gamma = [1.0, 2.0];
        let y = rms_norm(&x, &gamma, 1e-12);
        // RMS of the pre-gamma normalized vector is ~1.
        let rms = ((y[0] / gamma[0]).powi(2) + (y[1] / gamma[1]).powi(2)) / 2.0;
        assert!((rms.sqrt() - 1.0).abs() < 1e-6);
        assert_eq!(silu(0.0), 0.0);
        assert!(silu(1.0) > 0.0);
    }
}
