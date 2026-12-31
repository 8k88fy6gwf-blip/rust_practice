//! Group Relative Policy Optimization (GRPO) building blocks.
//!
//! Samples a group of answers per prompt, normalizes rewards within the group to get
//! advantages (no critic/value network), applies PPO-style clipping on the importance
//! ratio `π_θ / π_old`, and subtracts a KL penalty to the reference policy.

/// Group-normalized advantages: `(r_i - mean) / (std + eps)`.
/// Returns zeros when the group has zero variance (no learning signal).
pub fn group_advantages(rewards: &[f32]) -> Vec<f32> {
    if rewards.is_empty() {
        return Vec::new();
    }
    let n = rewards.len() as f32;
    let mean = rewards.iter().sum::<f32>() / n;
    let var = rewards.iter().map(|r| (r - mean).powi(2)).sum::<f32>() / n;
    let std = var.sqrt();
    if std < 1e-8 {
        return vec![0.0; rewards.len()];
    }
    rewards.iter().map(|r| (r - mean) / (std + 1e-8)).collect()
}

/// Per-token PPO-clipped surrogate for one sequence with advantage `adv`.
/// Returns the mean over tokens of `min(ρ·A, clip(ρ, 1-ε, 1+ε)·A)` (to be maximized).
pub fn clipped_surrogate(old_logp: &[f32], new_logp: &[f32], adv: f32, clip_eps: f32) -> f32 {
    assert_eq!(old_logp.len(), new_logp.len());
    assert!(!old_logp.is_empty());
    let lo = 1.0 - clip_eps;
    let hi = 1.0 + clip_eps;
    let mut total = 0.0f32;
    for (old, new) in old_logp.iter().zip(new_logp) {
        let ratio = (new - old).exp();
        let unclipped = ratio * adv;
        let clipped = ratio.clamp(lo, hi) * adv;
        total += unclipped.min(clipped);
    }
    total / old_logp.len() as f32
}

/// Unbiased k3 KL estimator per token: `exp(log q - log p) - (log q - log p) - 1`
/// where `log p` is reference log-prob and `log q` is current policy log-prob.
/// Always non-negative.
pub fn kl_k3(current_logp: f32, ref_logp: f32) -> f32 {
    let d = ref_logp - current_logp;
    d.exp() - d - 1.0
}

/// Full GRPO loss (to minimize) for one group.
///
/// * `old_logp[i]`, `new_logp[i]`, `ref_logp[i]` are per-token log-probs for answer `i`.
/// * `rewards[i]` is the verifiable reward for answer `i`.
/// * `beta` weights the KL penalty (set 0 for KL-free variants).
pub fn grpo_loss(
    old_logp: &[Vec<f32>],
    new_logp: &[Vec<f32>],
    ref_logp: &[Vec<f32>],
    rewards: &[f32],
    clip_eps: f32,
    beta: f32,
) -> f32 {
    let group = rewards.len();
    assert!(group > 0);
    assert_eq!(old_logp.len(), group);
    assert_eq!(new_logp.len(), group);
    assert_eq!(ref_logp.len(), group);
    let advantages = group_advantages(rewards);
    let mut loss = 0.0f32;
    let mut token_count = 0usize;
    for i in 0..group {
        let surrogate = clipped_surrogate(&old_logp[i], &new_logp[i], advantages[i], clip_eps);
        let kl: f32 = new_logp[i]
            .iter()
            .zip(&ref_logp[i])
            .map(|(&cur, &r)| kl_k3(cur, r))
            .sum::<f32>()
            / new_logp[i].len().max(1) as f32;
        loss += -surrogate + beta * kl;
        token_count += 1;
    }
    loss / token_count as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advantages_are_zero_mean_unit_variance() {
        let rewards = [1.0, 0.0, 1.0, 0.0, 0.5];
        let adv = group_advantages(&rewards);
        let mean: f32 = adv.iter().sum::<f32>() / adv.len() as f32;
        let var: f32 = adv.iter().map(|a| (a - mean).powi(2)).sum::<f32>() / adv.len() as f32;
        assert!(mean.abs() < 1e-5, "mean={mean}");
        assert!((var.sqrt() - 1.0).abs() < 1e-3, "std={}", var.sqrt());
        // Both correct answers get the same positive advantage.
        assert!(adv[0] > 0.0 && adv[2] > 0.0);
        assert!(adv[1] < 0.0 && adv[3] < 0.0);
    }

    #[test]
    fn zero_variance_rewards_give_no_signal() {
        assert_eq!(group_advantages(&[1.0, 1.0, 1.0]), vec![0.0, 0.0, 0.0]);
        assert!(clipped_surrogate(&[-1.0, -2.0], &[-1.0, -2.0], 0.0, 0.2).abs() < 1e-8);
    }

    #[test]
    fn clipping_bounds_positive_advantage_improvement() {
        let old = [-2.0f32, -2.0];
        // Ratio = e^1 ≈ 2.718 -> clipped to 1.2, so surrogate = 1.2 * adv.
        let new = [-1.0f32, -1.0];
        let adv = 1.0;
        let eps = 0.2;
        let surrogate = clipped_surrogate(&old, &new, adv, eps);
        assert!((surrogate - 1.2).abs() < 1e-5, "surrogate={surrogate}");
        // Without clipping it would be e^1.
        assert!(surrogate < (1.0f32).exp());
    }

    #[test]
    fn kl_estimator_is_nonnegative_and_zero_at_match() {
        assert_eq!(kl_k3(-1.0, -1.0), 0.0);
        for (cur, r) in [(-1.0, -0.5), (-2.0, -0.2), (-0.1, -3.0)] {
            assert!(kl_k3(cur, r) >= -1e-7, "cur={cur} ref={r}");
        }
    }

    #[test]
    fn grpo_loss_decreases_when_good_answer_becomes_more_likely() {
        let old = vec![vec![-1.0, -1.0], vec![-1.0, -1.0]];
        let ref_logp = old.clone();
        let rewards = [1.0, 0.0];
        let bad_new = old.clone();
        let good_new = vec![vec![-0.5, -0.5], vec![-1.5, -1.5]];
        let loss_same = grpo_loss(&old, &bad_new, &ref_logp, &rewards, 0.2, 0.01);
        let loss_good = grpo_loss(&old, &good_new, &ref_logp, &rewards, 0.2, 0.01);
        assert!(
            loss_good < loss_same,
            "expected improvement: good={loss_good} same={loss_same}"
        );
    }
}
