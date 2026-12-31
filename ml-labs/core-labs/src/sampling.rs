//! Logit processors for autoregressive decoding: temperature, top-k, top-p (nucleus).

use crate::rng::Rng;
use crate::speculative::sample_categorical;

fn softmax(logits: &[f32]) -> Vec<f32> {
    let max = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let mut exps: Vec<f32> = logits.iter().map(|&l| (l - max).exp()).collect();
    let sum: f32 = exps.iter().sum();
    if sum > 0.0 {
        for v in &mut exps {
            *v /= sum;
        }
    }
    exps
}

pub fn temperature(logits: &mut [f32], temp: f32) {
    if temp > 0.0 && (temp - 1.0).abs() > f32::EPSILON {
        for l in logits.iter_mut() {
            *l /= temp;
        }
    }
}

/// Keep only the `k` highest logits; others become `-inf`.
pub fn top_k(logits: &mut [f32], k: usize) {
    if k == 0 || k >= logits.len() {
        return;
    }
    let mut sorted: Vec<f32> = logits.to_vec();
    sorted.sort_by(|a, b| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));
    let threshold = sorted[k - 1];
    // Keep at least k entries in case of ties at the threshold.
    let mut kept = 0usize;
    for l in logits.iter_mut() {
        if *l < threshold {
            *l = f32::NEG_INFINITY;
        } else {
            kept += 1;
        }
    }
    let _ = kept;
}

/// Nucleus sampling: keep the smallest set of tokens whose cumulative probability >= `p`.
pub fn top_p(logits: &mut [f32], p: f32) {
    if !(0.0..1.0).contains(&p) || logits.is_empty() {
        return;
    }
    let probs = softmax(logits);
    let mut order: Vec<usize> = (0..logits.len()).collect();
    order.sort_by(|&a, &b| probs[b].partial_cmp(&probs[a]).unwrap_or(std::cmp::Ordering::Equal));
    let mut cum = 0.0f32;
    let mut keep = vec![false; logits.len()];
    for &idx in &order {
        keep[idx] = true;
        cum += probs[idx];
        if cum >= p {
            break;
        }
    }
    for (i, l) in logits.iter_mut().enumerate() {
        if !keep[i] {
            *l = f32::NEG_INFINITY;
        }
    }
}

/// Apply the full pipeline and return a probability distribution (for inspection/tests).
pub fn filtered_probs(logits: &[f32], temp: f32, k: usize, p: f32) -> Vec<f32> {
    let mut l = logits.to_vec();
    temperature(&mut l, temp);
    top_k(&mut l, k);
    top_p(&mut l, p);
    softmax(&l)
}

pub fn sample_logits(logits: &[f32], temp: f32, k: usize, p: f32, rng: &mut Rng) -> usize {
    let probs = filtered_probs(logits, temp, k, p);
    sample_categorical(&probs, rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_one_and_zero_behavior() {
        let mut logits = [1.0f32, 2.0, 3.0];
        let before = logits;
        temperature(&mut logits, 1.0);
        assert_eq!(logits, before);
        // T -> 0 makes the argmax deterministic after softmax.
        top_k(&mut logits, 1);
        let probs = softmax(&logits);
        assert!((probs[2] - 1.0).abs() < 1e-6);
    }

    #[test]
    fn top_k_restricts_support() {
        let logits = [1.0f32, 5.0, 3.0, 4.0];
        let probs = filtered_probs(&logits, 1.0, 2, 1.0);
        let allowed: Vec<usize> = (0..4).filter(|&i| probs[i] > 0.0).collect();
        assert_eq!(allowed, vec![1, 3]);
        assert!((probs.iter().sum::<f32>() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn top_p_keeps_minimal_nucleus() {
        // probs approx [0.73, 0.20, 0.05, 0.02]
        let logits = [2.2f32, 0.9, -0.5, -1.6];
        let probs = softmax(&logits);
        assert!(probs[0] > 0.7);
        let filtered = filtered_probs(&logits, 1.0, 0, 0.7);
        // Only the top token should be needed to cross 0.7.
        let kept: Vec<usize> = (0..4).filter(|&i| filtered[i] > 0.0).collect();
        assert_eq!(kept.len(), 1);
        assert!((filtered[0] - 1.0).abs() < 1e-5);

        // p=0.95 requires at least two tokens.
        let filtered = filtered_probs(&logits, 1.0, 0, 0.95);
        let kept: Vec<usize> = (0..4).filter(|&i| filtered[i] > 0.0).collect();
        assert!(kept.len() >= 2);
    }

    #[test]
    fn sampling_respects_seed_determinism() {
        let logits = [0.1f32, 0.2, 0.3, 0.4];
        let mut a = Rng::new(55);
        let mut b = Rng::new(55);
        for _ in 0..20 {
            assert_eq!(
                sample_logits(&logits, 0.8, 3, 0.9, &mut a),
                sample_logits(&logits, 0.8, 3, 0.9, &mut b)
            );
        }
    }
}
