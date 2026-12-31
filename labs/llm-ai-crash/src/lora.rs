//! Stage 7 — LoRA: low-rank fine-tuning adapters.
//!
//! Freeze the pretrained weight `W` (`d_out × d_in`) and learn `ΔW = (α/r) B A`
//! where `A` is `r × d_in` and `B` is `d_out × r`. With `r << min(d_in, d_out)`
//! the trainable parameter count shrinks dramatically, and at inference the
//! delta can be merged back into `W` with no extra latency.

struct Lcg(u64);

impl Lcg {
    fn new(seed: u64) -> Self {
        Self(seed ^ 0x517C_C1B7_2722_0A95)
    }
    fn next_f64(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn uniform(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next_f64()
    }
}

pub fn matvec(w: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
    w.iter()
        .map(|row| row.iter().zip(x).map(|(a, b)| a * b).sum())
        .collect()
}

#[derive(Debug, Clone)]
pub struct LoraAdapter {
    pub d_in: usize,
    pub d_out: usize,
    pub rank: usize,
    pub alpha: f64,
    /// `a` is `rank × d_in` (usually random / Kaiming init).
    pub a: Vec<Vec<f64>>,
    /// `b` is `d_out × rank` (zero-initialized so ΔW starts at 0).
    pub b: Vec<Vec<f64>>,
}

impl LoraAdapter {
    pub fn new(d_in: usize, d_out: usize, rank: usize, alpha: f64, seed: u64) -> Self {
        assert!(rank > 0 && d_in > 0 && d_out > 0);
        let mut rng = Lcg::new(seed);
        let scale = 1.0 / (rank as f64).sqrt();
        let a = (0..rank)
            .map(|_| (0..d_in).map(|_| rng.uniform(-scale, scale)).collect())
            .collect();
        let b = vec![vec![0.0; rank]; d_out];
        Self {
            d_in,
            d_out,
            rank,
            alpha,
            a,
            b,
        }
    }

    pub fn scale(&self) -> f64 {
        self.alpha / self.rank as f64
    }

    /// The low-rank weight update `ΔW = (α/r) B A`, shaped `d_out × d_in`.
    pub fn delta_w(&self) -> Vec<Vec<f64>> {
        let s = self.scale();
        let mut delta = vec![vec![0.0; self.d_in]; self.d_out];
        for i in 0..self.d_out {
            for k in 0..self.rank {
                let coeff = s * self.b[i][k];
                if coeff == 0.0 {
                    continue;
                }
                for j in 0..self.d_in {
                    delta[i][j] += coeff * self.a[k][j];
                }
            }
        }
        delta
    }

    /// `W x + (α/r) B (A x)` without materializing `ΔW`.
    pub fn forward(&self, w: &[Vec<f64>], x: &[f64]) -> Vec<f64> {
        assert_eq!(w.len(), self.d_out);
        assert_eq!(x.len(), self.d_in);
        let mut out = matvec(w, x);
        let ax = matvec(&self.a, x);
        let bax = matvec(&self.b, &ax);
        let s = self.scale();
        for (o, delta) in out.iter_mut().zip(bax) {
            *o += s * delta;
        }
        out
    }

    /// Return `W + ΔW` for inference without the adapter.
    pub fn merge(&self, w: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let delta = self.delta_w();
        let mut merged = w.to_vec();
        for i in 0..self.d_out {
            for j in 0..self.d_in {
                merged[i][j] += delta[i][j];
            }
        }
        merged
    }

    /// Recover the base weight from a merged matrix: `W = W_merged - ΔW`.
    pub fn unmerge(&self, merged: &[Vec<f64>]) -> Vec<Vec<f64>> {
        let delta = self.delta_w();
        let mut base = merged.to_vec();
        for i in 0..self.d_out {
            for j in 0..self.d_in {
                base[i][j] -= delta[i][j];
            }
        }
        base
    }

    pub fn trainable_params(&self) -> usize {
        self.rank * self.d_in + self.d_out * self.rank
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_weight() -> Vec<Vec<f64>> {
        vec![vec![1.0, -2.0], vec![0.5, 3.0]]
    }

    #[test]
    fn zero_b_adapter_is_initially_an_identity_update() {
        let adapter = LoraAdapter::new(2, 2, 1, 2.0, 7);
        let w = base_weight();
        let x = [1.5, -0.5];
        assert_eq!(adapter.forward(&w, &x), matvec(&w, &x));
        assert_eq!(adapter.delta_w(), vec![vec![0.0, 0.0], vec![0.0, 0.0]]);
        assert_eq!(adapter.merge(&w), w);
    }

    #[test]
    fn forward_matches_merged_weight() {
        let mut adapter = LoraAdapter::new(2, 2, 1, 2.0, 1);
        adapter.a = vec![vec![1.0, 0.5]];
        adapter.b = vec![vec![0.2], vec![0.4]];
        let w = base_weight();
        let x = [1.0, 2.0];
        let merged = adapter.merge(&w);
        let via_merge = matvec(&merged, &x);
        let via_low_rank = adapter.forward(&w, &x);
        for (a, b) in via_merge.iter().zip(&via_low_rank) {
            assert!((a - b).abs() < 1e-12);
        }
        // scale = alpha / rank = 2.0 -> delta = 2 * B A
        assert_eq!(adapter.delta_w(), vec![vec![0.4, 0.2], vec![0.8, 0.4]]);
    }

    #[test]
    fn merge_then_unmerge_round_trips() {
        let mut adapter = LoraAdapter::new(3, 2, 2, 4.0, 11);
        adapter.b = vec![vec![0.5, -0.25], vec![0.1, 0.7]];
        let w = vec![vec![1.0, 2.0, 3.0], vec![-1.0, 0.5, 0.25]];
        let merged = adapter.merge(&w);
        assert_ne!(merged, w);
        let restored = adapter.unmerge(&merged);
        for (row_a, row_b) in w.iter().zip(&restored) {
            for (a, b) in row_a.iter().zip(row_b) {
                assert!((a - b).abs() < 1e-12);
            }
        }
        // scale = 4 / 2 = 2
        assert_eq!(adapter.scale(), 2.0);
    }

    #[test]
    fn low_rank_saves_parameters() {
        let d_in = 16;
        let d_out = 8;
        let full = d_in * d_out;
        let adapter = LoraAdapter::new(d_in, d_out, 2, 8.0, 5);
        assert_eq!(adapter.trainable_params(), 2 * (d_in + d_out));
        assert!(adapter.trainable_params() < full / 2);
        // delta_w has the exact full shape and is finite.
        let delta = adapter.delta_w();
        assert_eq!(delta.len(), d_out);
        assert!(delta.iter().all(|row| row.len() == d_in));
        assert!(delta.iter().flatten().all(|v| v.is_finite()));
    }
}
