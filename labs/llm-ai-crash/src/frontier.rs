//! Stage 9 — Frontier research toolbox: scaling laws, pass@k, DDPM diffusion, self-consistency.
//!
//! These are the quantitative tools behind modern AI research: how loss scales with
//! parameters and data (Chinchilla), how to estimate functional correctness from
//! small sample counts (pass@k), how generative diffusion models reverse noise, and
//! how test-time compute aggregates multiple samples (majority voting).

use std::collections::BTreeMap;

// Chinchilla-style constants (Hoffmann et al., 2022, Approach 3).
const E: f64 = 1.69;
const A: f64 = 406.4;
const B: f64 = 410.7;
const ALPHA: f64 = 0.34;
const BETA: f64 = 0.28;

/// Predicted loss `L(N, D) = E + A / N^α + B / D^β`.
pub fn scaling_law_loss(n_params: f64, n_tokens: f64) -> f64 {
    assert!(n_params > 0.0 && n_tokens > 0.0);
    E + A / n_params.powf(ALPHA) + B / n_tokens.powf(BETA)
}

/// Compute-optimal allocation for a training budget `C` FLOPs (`C ≈ 6 N D`).
/// Returns `(n_params, n_tokens, predicted_loss)`.
pub fn chinchilla_allocation(compute_flops: f64) -> (f64, f64, f64) {
    assert!(compute_flops > 0.0);
    let exponent = 1.0 / (ALPHA + BETA);
    let ratio = (ALPHA * A) / (BETA * B);
    let params = ratio.powf(exponent) * (compute_flops / 6.0).powf(BETA * exponent);
    let tokens = compute_flops / (6.0 * params);
    let loss = scaling_law_loss(params, tokens);
    (params, tokens, loss)
}

/// Unbiased estimator of pass@k from `n` samples of which `c` are correct
/// (Chen et al., 2021): `1 - C(n-c, k) / C(n, k)`.
pub fn pass_at_k(n: usize, c: usize, k: usize) -> f64 {
    assert!(n >= 1 && k >= 1 && c <= n, "invalid pass@k inputs");
    let k = k.min(n);
    if c == 0 {
        return 0.0;
    }
    if n - c < k {
        return 1.0;
    }
    let mut miss = 1.0f64;
    for i in 0..k {
        miss *= (n - c - i) as f64 / (n - i) as f64;
    }
    1.0 - miss
}

/// Linear DDPM noise schedule from `beta_start` to `beta_end`.
pub fn linear_beta_schedule(timesteps: usize, beta_start: f64, beta_end: f64) -> Vec<f64> {
    assert!(timesteps >= 1);
    if timesteps == 1 {
        return vec![beta_start];
    }
    (0..timesteps)
        .map(|t| beta_start + (beta_end - beta_start) * t as f64 / (timesteps - 1) as f64)
        .collect()
}

/// Cumulative products `ᾱ_t = Π_{s<=t} (1 - β_s)`.
pub fn alpha_bars(betas: &[f64]) -> Vec<f64> {
    let mut acc = 1.0;
    betas
        .iter()
        .map(|&b| {
            acc *= 1.0 - b;
            acc
        })
        .collect()
}

/// Forward diffusion `q(x_t | x_0) = sqrt(ᾱ_t) x_0 + sqrt(1 - ᾱ_t) ε`.
pub fn q_sample(x0: f64, noise: f64, alpha_bar: f64) -> f64 {
    alpha_bar.sqrt() * x0 + (1.0 - alpha_bar).sqrt() * noise
}

/// One DDPM reverse step's posterior mean (deterministic part; the variance term
/// is added separately in stochastic sampling). `t >= 1` because `t = 0` is the
/// final denoising step onto the data.
pub fn ddpm_reverse_mean(
    x_t: f64,
    t: usize,
    predicted_noise: f64,
    betas: &[f64],
    alpha_bars: &[f64],
) -> f64 {
    assert!(t < betas.len() && t < alpha_bars.len());
    let beta_t = betas[t];
    let alpha_t = 1.0 - beta_t;
    let ab_t = alpha_bars[t];
    (x_t - beta_t / (1.0 - ab_t).sqrt() * predicted_noise) / alpha_t.sqrt()
}

/// Majority vote over sampled answers; ties go to the smaller answer id.
pub fn majority_vote(votes: &[usize]) -> Option<usize> {
    if votes.is_empty() {
        return None;
    }
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for &v in votes {
        *counts.entry(v).or_insert(0) += 1;
    }
    let mut best = None;
    let mut best_count = 0usize;
    for (answer, count) in counts {
        if count > best_count {
            best = Some(answer);
            best_count = count;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scaling_law_decreases_with_params_and_data() {
        let l1 = scaling_law_loss(1e8, 2e9);
        let l2 = scaling_law_loss(1e9, 2e9);
        let l3 = scaling_law_loss(1e8, 2e10);
        assert!(l2 < l1 && l3 < l1);
        assert!(l1 > E);
        // Doubling data lowers loss but with diminishing returns.
        let l4 = scaling_law_loss(1e8, 4e9);
        let gain1 = l1 - l4;
        let gain2 = l4 - scaling_law_loss(1e8, 8e9);
        assert!(gain1 > 0.0 && gain2 > 0.0 && gain2 < gain1);
    }

    #[test]
    fn chinchilla_allocation_scales_with_compute() {
        let (n1, d1, loss1) = chinchilla_allocation(1e19);
        let (n2, d2, loss2) = chinchilla_allocation(1e21);
        assert!(n2 > n1 && d2 > d1 && loss2 < loss1);
        assert!(n1 > 0.0 && d1 > 0.0 && loss1.is_finite());
        // 100x compute should grow params by roughly 100^(β/(α+β)) ≈ 12.6x.
        let growth = n2 / n1;
        assert!(growth > 8.0 && growth < 20.0, "unexpected scaling {growth}");
    }

    #[test]
    fn pass_at_k_matches_combinatorics() {
        assert!((pass_at_k(10, 5, 1) - 0.5).abs() < 1e-12);
        assert!((pass_at_k(5, 2, 2) - 0.7).abs() < 1e-12); // 1 - C(3,2)/C(5,2)
        assert_eq!(pass_at_k(10, 0, 5), 0.0);
        assert_eq!(pass_at_k(10, 1, 10), 1.0);
        let p1 = pass_at_k(20, 3, 1);
        let p5 = pass_at_k(20, 3, 5);
        let p20 = pass_at_k(20, 3, 20);
        assert!(p1 < p5 && p5 < p20 && p20 == 1.0);
    }

    #[test]
    fn diffusion_schedule_and_reverse_step_are_consistent() {
        let betas = linear_beta_schedule(1000, 1e-4, 0.02);
        assert_eq!(betas.len(), 1000);
        assert!((betas[0] - 1e-4).abs() < 1e-12);
        assert!((betas[999] - 0.02).abs() < 1e-12);
        assert_eq!(linear_beta_schedule(1, 0.1, 0.2), vec![0.1]);

        let ab = alpha_bars(&betas);
        assert!(ab.windows(2).all(|w| w[1] < w[0]));
        assert!(ab[0] > 0.999 && ab[999] < 0.001);

        // At t = 0, forward noise + exact reverse mean recovers x0.
        let x0 = 1.5;
        let noise = -0.75;
        let x_t = q_sample(x0, noise, ab[0]);
        let recovered = ddpm_reverse_mean(x_t, 0, noise, &betas, &ab);
        assert!((recovered - x0).abs() < 1e-9);
        // With zero noise and fully diffused alpha_bar, q_sample shrinks x0.
        assert!((q_sample(x0, 0.0, ab[999]) - x0 * ab[999].sqrt()).abs() < 1e-12);
    }

    #[test]
    fn majority_vote_picks_frequent_and_breaks_ties_low() {
        assert_eq!(majority_vote(&[3, 1, 3, 2, 3]), Some(3));
        assert_eq!(majority_vote(&[4, 2, 4, 2]), Some(2));
        assert_eq!(majority_vote(&[]), None);
        assert_eq!(majority_vote(&[7]), Some(7));
    }
}
