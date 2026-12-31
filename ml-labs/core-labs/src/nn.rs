//! Transformer building blocks: normalizations, activations, SwiGLU, and RoPE.

/// Root-mean-square layer norm over one feature vector (no mean subtraction, no bias).
pub fn rmsnorm(x: &[f32], weight: &[f32], eps: f32) -> Vec<f32> {
    assert_eq!(x.len(), weight.len());
    let mean_sq = x.iter().map(|&v| v * v).sum::<f32>() / x.len() as f32;
    let inv = 1.0 / (mean_sq + eps).sqrt();
    x.iter()
        .zip(weight)
        .map(|(&v, &w)| v * inv * w)
        .collect()
}

pub fn silu(x: f32) -> f32 {
    x / (1.0 + (-x).exp())
}

pub fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// SwiGLU: `silu(gate) * up` elementwise.
pub fn swiglu(gate: &[f32], up: &[f32]) -> Vec<f32> {
    assert_eq!(gate.len(), up.len());
    gate.iter()
        .zip(up)
        .map(|(&g, &u)| silu(g) * u)
        .collect()
}

pub fn gelu_tanh(x: f32) -> f32 {
    // Approximate GELU as used by GPT-2/BERT.
    let c = (2.0 / std::f32::consts::PI).sqrt();
    0.5 * x * (1.0 + (c * (x + 0.044715 * x * x * x)).tanh())
}

/// Apply rotary positional embeddings (RoPE) to a head vector at position `pos`.
///
/// Pairs `(x[2i], x[2i+1])` are rotated by `theta_i = pos * base^(-2i/d)`.
/// The exponent for the first pair is `0`, the last is nearly `pos`.
pub fn rope(x: &[f32], pos: usize, base: f32) -> Vec<f32> {
    assert!(x.len() % 2 == 0, "RoPE needs an even head dimension");
    let d = x.len();
    let mut out = vec![0.0f32; d];
    let pos = pos as f32;
    for i in 0..d / 2 {
        let exponent = (2 * i) as f32 / d as f32;
        let theta = pos / base.powf(exponent);
        let (sin, cos) = theta.sin_cos();
        let a = x[2 * i];
        let b = x[2 * i + 1];
        out[2 * i] = a * cos - b * sin;
        out[2 * i + 1] = a * sin + b * cos;
    }
    out
}

pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rmsnorm_scales_to_unit_rms() {
        let x = [3.0, 4.0, 0.0, 0.0];
        let out = rmsnorm(&x, &[1.0; 4], 0.0);
        // mean square = (9+16)/4 = 6.25, rms = 2.5
        assert!((out[0] - 1.2).abs() < 1e-6);
        assert!((out[1] - 1.6).abs() < 1e-6);
        let ms: f32 = out.iter().map(|v| v * v).sum::<f32>() / 4.0;
        assert!((ms - 1.0).abs() < 1e-5);
    }

    #[test]
    fn swiglu_matches_formula() {
        let gate = [-1.0, 0.0, 2.0];
        let up = [2.0, 3.0, -4.0];
        let out = swiglu(&gate, &up);
        for i in 0..3 {
            assert!((out[i] - silu(gate[i]) * up[i]).abs() < 1e-6);
        }
    }

    #[test]
    fn rope_preserves_norm_and_relative_position() {
        let q = [0.3f32, -0.7, 1.2, 0.5];
        let k = [-0.2f32, 0.9, 0.4, -1.1];
        let base = 10_000.0f32;

        let rotated = rope(&q, 5, base);
        let norm_q: f32 = dot(&q, &q).sqrt();
        let norm_r: f32 = dot(&rotated, &rotated).sqrt();
        assert!((norm_q - norm_r).abs() < 1e-5);

        // dot(R(m) q, R(n) k) == dot(q, R(n - m) k)
        let m = 3usize;
        let n = 11usize;
        let lhs = dot(&rope(&q, m, base), &rope(&k, n, base));
        let rhs = dot(&q, &rope(&k, n - m, base));
        assert!((lhs - rhs).abs() < 1e-4, "lhs={lhs} rhs={rhs}");
    }
}
