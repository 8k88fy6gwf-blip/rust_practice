//! Rejection-sampling speculative decoding that preserves the exact target distribution.
//!
//! Given draft probabilities `q` and target probabilities `p` over a small vocabulary,
//! we sample a token from `q`, accept it with probability `min(1, p(x)/q(x))`, and on
//! rejection sample from the residual `norm(max(0, p - q))`.

use crate::rng::Rng;

pub fn residual_distribution(p: &[f32], q: &[f32]) -> Vec<f32> {
    assert_eq!(p.len(), q.len());
    let mut r: Vec<f32> = p.iter().zip(q).map(|(pi, qi)| (pi - qi).max(0.0)).collect();
    let sum: f32 = r.iter().sum();
    if sum > 0.0 {
        for v in &mut r {
            *v /= sum;
        }
    }
    r
}

/// Draw from a normalized categorical distribution.
pub fn sample_categorical(probs: &[f32], rng: &mut Rng) -> usize {
    let total: f32 = probs.iter().sum();
    let mut u = rng.next_f32() * total;
    for (i, &p) in probs.iter().enumerate() {
        if u < p {
            return i;
        }
        u -= p;
    }
    probs.len().saturating_sub(1)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Accepted,
    Rejected(usize),
}

/// One speculative step. Returns `(token, outcome)`. `p`/`q` must sum to 1.
/// The accepted token is drawn from the target distribution in expectation.
pub fn speculative_step(p: &[f32], q: &[f32], rng: &mut Rng) -> (usize, Outcome) {
    assert_eq!(p.len(), q.len());
    let x = sample_categorical(q, rng);
    let accept = if q[x] <= 0.0 {
        1.0
    } else {
        (p[x] / q[x]).min(1.0)
    };
    if rng.next_f32() < accept {
        (x, Outcome::Accepted)
    } else {
        let residual = residual_distribution(p, q);
        let token = sample_categorical(&residual, rng);
        (token, Outcome::Rejected(token))
    }
}

/// Expected number of accepted tokens per draft proposal (a proxy for speedup).
pub fn expected_acceptance(p: &[f32], q: &[f32]) -> f32 {
    p.iter().zip(q).map(|(pi, qi)| pi.min(*qi)).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn residual_sums_to_one_and_is_zero_when_distributions_match() {
        let p = [0.2, 0.3, 0.5];
        let q = [0.2, 0.3, 0.5];
        let r = residual_distribution(&p, &q);
        assert!(r.iter().all(|&v| v.abs() < 1e-7));

        let p2 = [0.5, 0.3, 0.2];
        let q2 = [0.1, 0.3, 0.6];
        let r2 = residual_distribution(&p2, &q2);
        let sum: f32 = r2.iter().sum();
        assert!((sum - 1.0).abs() < 1e-5);
        assert!(r2[0] > 0.0 && r2[2] == 0.0);
    }

    #[test]
    fn empirical_distribution_matches_target_exactly() {
        let p = [0.1f32, 0.6, 0.2, 0.1];
        let q = [0.4f32, 0.2, 0.2, 0.2];
        let mut rng = Rng::new(2024);
        let mut counts = [0usize; 4];
        let trials = 200_000;
        for _ in 0..trials {
            let (token, _) = speculative_step(&p, &q, &mut rng);
            counts[token] += 1;
        }
        for i in 0..4 {
            let empirical = counts[i] as f32 / trials as f32;
            assert!(
                (empirical - p[i]).abs() < 0.008,
                "token {i}: empirical {empirical} vs target {}",
                p[i]
            );
        }
    }

    #[test]
    fn acceptance_rate_matches_overlap() {
        let p = [0.5f32, 0.5];
        let q = [0.25f32, 0.75];
        // sum min(p, q) = 0.25 + 0.5 = 0.75
        assert!((expected_acceptance(&p, &q) - 0.75).abs() < 1e-6);
    }
}
