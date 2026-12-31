//! Stage 8 — From next-token loss to alignment: cross-entropy, DPO, GRPO, PPO clipping.
//!
//! Pretraining minimizes cross-entropy on text. Post-training optimizes preferences
//! (DPO) or verifiable rewards (GRPO) with PPO-style probability-ratio clipping.
//! The functions here are the numerical core behind both objectives.

pub fn log_softmax(logits: &[f64]) -> Vec<f64> {
    if logits.is_empty() {
        return Vec::new();
    }
    let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let log_sum_exp = max + logits.iter().map(|&x| (x - max).exp()).sum::<f64>().ln();
    logits.iter().map(|&x| x - log_sum_exp).collect()
}

pub fn cross_entropy(logits: &[f64], target: usize) -> f64 {
    assert!(target < logits.len());
    -log_softmax(logits)[target]
}

/// Stable `ln(1 + exp(x))`.
pub fn softplus(x: f64) -> f64 {
    if x > 0.0 {
        x + (-x).exp().ln_1p()
    } else {
        x.exp().ln_1p()
    }
}

/// Direct Preference Optimization loss for one chosen/rejected pair.
///
/// `loss = -ln σ(β · [(log πθ(y_w) - log πθ(y_l)) - (log πref(y_w) - log πref(y_l))])`
pub fn dpo_loss(
    policy_chosen_logp: f64,
    policy_rejected_logp: f64,
    ref_chosen_logp: f64,
    ref_rejected_logp: f64,
    beta: f64,
) -> f64 {
    let margin = beta
        * ((policy_chosen_logp - policy_rejected_logp)
            - (ref_chosen_logp - ref_rejected_logp));
    softplus(-margin)
}

/// Implicit reward used by DPO: `r(y) = β (log πθ(y) - log πref(y))`.
pub fn dpo_implicit_reward(policy_logp: f64, ref_logp: f64, beta: f64) -> f64 {
    beta * (policy_logp - ref_logp)
}

/// Group Relative Policy Optimization advantages: normalize rewards within a
/// sampled group. Degenerate groups (all equal rewards) produce zero advantage.
pub fn group_advantages(rewards: &[f64]) -> Vec<f64> {
    if rewards.is_empty() {
        return Vec::new();
    }
    let n = rewards.len() as f64;
    let mean = rewards.iter().sum::<f64>() / n;
    let var = rewards
        .iter()
        .map(|r| (r - mean).powi(2))
        .sum::<f64>()
        / n;
    let std = var.sqrt();
    if std < 1e-12 {
        vec![0.0; rewards.len()]
    } else {
        rewards.iter().map(|r| (r - mean) / std).collect()
    }
}

/// PPO/GRPO clipped surrogate for one token: `min(ρ Â, clip(ρ, 1-ε, 1+ε) Â)`.
pub fn ppo_clipped_surrogate(ratio: f64, advantage: f64, eps: f64) -> f64 {
    let clipped = ratio.clamp(1.0 - eps, 1.0 + eps);
    (ratio * advantage).min(clipped * advantage)
}

/// Sequence-level GRPO objective (to maximize): mean clipped surrogate minus
/// `β` times the per-token k3 KL estimate `exp(r) - r - 1`, `r = log πref - log πθ`.
pub fn grpo_objective(
    old_logp: &[f64],
    new_logp: &[f64],
    ref_logp: &[f64],
    advantage: f64,
    beta: f64,
    eps: f64,
) -> f64 {
    assert_eq!(old_logp.len(), new_logp.len());
    assert_eq!(old_logp.len(), ref_logp.len());
    if old_logp.is_empty() {
        return 0.0;
    }
    let mut surrogate = 0.0;
    let mut kl = 0.0;
    for i in 0..old_logp.len() {
        let ratio = (new_logp[i] - old_logp[i]).exp();
        surrogate += ppo_clipped_surrogate(ratio, advantage, eps);
        let log_ratio = ref_logp[i] - new_logp[i];
        kl += log_ratio.exp() - log_ratio - 1.0;
    }
    let n = old_logp.len() as f64;
    surrogate / n - beta * kl / n
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cross_entropy_matches_softmax_math() {
        let logits = [0.0, 0.0, 0.0, 0.0];
        assert!((cross_entropy(&logits, 2) - 4f64.ln()).abs() < 1e-12);
        let peaked = [8.0, -3.0, 0.0];
        assert!(cross_entropy(&peaked, 0) < 0.01);
        assert!(cross_entropy(&peaked, 1) > 8.0);

        let lp = log_softmax(&[1.0, 2.0, 3.0]);
        let sum_exp: f64 = lp.iter().map(|x| x.exp()).sum();
        assert!((sum_exp - 1.0).abs() < 1e-12);
        assert!(lp.iter().all(|x| x.is_finite() && *x <= 0.0));
    }

    #[test]
    fn dpo_loss_is_ln2_at_reference_and_improves_with_margin() {
        let equal = dpo_loss(-1.0, -2.0, -1.0, -2.0, 0.1);
        assert!((equal - 2f64.ln()).abs() < 1e-12);

        let before = dpo_loss(-1.0, -2.0, -1.0, -2.0, 0.5);
        // Policy now assigns much higher likelihood to the chosen answer.
        let after = dpo_loss(-0.7, -2.4, -1.0, -2.0, 0.5);
        assert!(after < before);
        // Numerically stable for extreme margins: a huge positive margin drives
        // the loss to zero, a huge negative margin grows linearly without inf.
        let tiny = dpo_loss(1000.0, -1000.0, 0.0, 0.0, 1.0);
        assert!(tiny.is_finite() && tiny < 1e-12);
        let huge = dpo_loss(-1000.0, 1000.0, 0.0, 0.0, 1.0);
        assert!(huge.is_finite() && (huge - 2000.0).abs() < 1e-9);
        assert_eq!(dpo_implicit_reward(-1.0, -2.0, 0.5), 0.5);
    }

    #[test]
    fn grpo_advantages_are_group_normalized() {
        let adv = group_advantages(&[1.0, 2.0, 3.0, 4.0]);
        let mean: f64 = adv.iter().sum::<f64>() / adv.len() as f64;
        let var: f64 = adv.iter().map(|a| a * a).sum::<f64>() / adv.len() as f64;
        assert!(mean.abs() < 1e-12);
        assert!((var - 1.0).abs() < 1e-12);
        assert_eq!(adv[0], -adv[3]);
        assert_eq!(group_advantages(&[5.0, 5.0, 5.0]), vec![0.0, 0.0, 0.0]);
        assert!(group_advantages(&[]).is_empty());
    }

    #[test]
    fn ppo_clipping_is_pessimistic_for_both_signs() {
        // Positive advantage: reward increasing the ratio, but cap the upside.
        assert!((ppo_clipped_surrogate(1.5, 1.0, 0.2) - 1.2).abs() < 1e-12);
        assert!((ppo_clipped_surrogate(1.1, 1.0, 0.2) - 1.1).abs() < 1e-12);
        // Negative advantage: decreasing the ratio is good, but capped on the downside;
        // increasing the ratio keeps the larger penalty.
        assert!((ppo_clipped_surrogate(0.5, -1.0, 0.2) + 0.8).abs() < 1e-12);
        assert!((ppo_clipped_surrogate(1.5, -1.0, 0.2) + 1.5).abs() < 1e-12);
    }

    #[test]
    fn grpo_objective_rewards_better_actions_and_penalizes_kl() {
        let old = [-1.0, -2.0];
        let new = [-1.0, -2.0];
        let reference = [-1.0, -2.0];
        // Unchanged policy: surrogate = advantage, KL = 0.
        assert!((grpo_objective(&old, &new, &reference, 1.0, 0.0, 0.2) - 1.0).abs() < 1e-12);
        // Shifted policy with a 1.5x ratio is clipped to 1.2.
        let shifted = [old[0] + 1.5f64.ln(), old[1] + 1.5f64.ln()];
        let obj = grpo_objective(&old, &shifted, &reference, 1.0, 0.0, 0.2);
        assert!((obj - 1.2).abs() < 1e-12);
        // KL penalty reduces the objective when the policy drifts from the reference.
        let penalized = grpo_objective(&old, &shifted, &reference, 1.0, 0.5, 0.2);
        assert!(penalized < obj);
        assert!(softplus(0.0) - 2f64.ln() < 1e-12);
    }
}
