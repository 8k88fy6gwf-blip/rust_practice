//! Mixture-of-Experts routing: top-k selection with bias-only balancing.
//!
//! DeepSeek-V3 selects top-k experts by `affinity_i + bias_i`, uses the *unbiased*
//! affinity as the gate weight, and nudges `bias_i` up/down after each step based on
//! observed expert load. Because the bias never enters the differentiable loss, there
//! is no gradient conflict between load balancing and the language-modeling objective.

/// Selects the top-`k` experts by `affinity[i] + bias[i]`, returning `(index, affinity)`.
/// The returned weight is the unbiased affinity; ties break by lower index.
pub fn top_k_experts(affinity: &[f32], bias: &[f32], k: usize) -> Vec<(usize, f32)> {
    assert_eq!(affinity.len(), bias.len());
    let mut order: Vec<usize> = (0..affinity.len()).collect();
    order.sort_by(|&a, &b| {
        let sa = affinity[a] + bias[a];
        let sb = affinity[b] + bias[b];
        sb.partial_cmp(&sa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.cmp(&b))
    });
    order
        .into_iter()
        .take(k)
        .map(|i| (i, affinity[i]))
        .collect()
}

/// Normalize the selected gate weights to sum to 1 (common routing variant).
pub fn normalized_gates(selected: &[(usize, f32)]) -> Vec<(usize, f32)> {
    let sum: f32 = selected.iter().map(|(_, w)| *w).sum();
    if sum <= 0.0 {
        return selected.to_vec();
    }
    selected
        .iter()
        .map(|&(i, w)| (i, w / sum))
        .collect()
}

/// Update per-expert selection biases after a batch based on observed token counts.
pub fn update_balance_bias(bias: &mut [f32], loads: &[u32], gamma: f32, tol: f64) {
    assert_eq!(bias.len(), loads.len());
    let total: u64 = loads.iter().map(|&x| x as u64).sum();
    if total == 0 {
        return;
    }
    let avg = total as f64 / loads.len() as f64;
    for (b, &load) in bias.iter_mut().zip(loads) {
        let ratio = load as f64 / avg;
        if ratio > 1.0 + tol {
            *b -= gamma;
        } else if ratio < 1.0 - tol {
            *b += gamma;
        }
    }
}

/// Shannon entropy (nats) of the expert load distribution; higher is more balanced.
pub fn load_entropy(loads: &[u32]) -> f64 {
    let total: u64 = loads.iter().map(|&x| x as u64).sum();
    if total == 0 {
        return 0.0;
    }
    let mut h = 0.0;
    for &l in loads {
        if l > 0 {
            let p = l as f64 / total as f64;
            h -= p * p.ln();
        }
    }
    h
}

/// Simulate routed loads for a fixed set of tokens given current biases.
pub fn simulate_loads(
    affinities: &[Vec<f32>],
    bias: &[f32],
    k: usize,
    num_experts: usize,
) -> Vec<u32> {
    let mut loads = vec![0u32; num_experts];
    for token in affinities {
        for (expert, _) in top_k_experts(token, bias, k) {
            loads[expert] += 1;
        }
    }
    loads
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rng::Rng;

    #[test]
    fn top_k_uses_bias_for_selection_but_returns_unbiased_weight() {
        let affinity = [0.9, 0.8, 0.1];
        let bias = [0.0, 0.0, 2.0];
        let selected = top_k_experts(&affinity, &bias, 2);
        // Expert 2 is boosted into the top set despite low affinity.
        let idx: Vec<usize> = selected.iter().map(|(i, _)| *i).collect();
        assert_eq!(idx, vec![2, 0]);
        // Weight is the original affinity, not affinity + bias.
        assert_eq!(selected[0], (2, 0.1));
        assert_eq!(selected[1], (0, 0.9));
    }

    #[test]
    fn bias_updates_push_toward_balance() {
        let mut bias = vec![0.0f32; 4];
        let mut loads = [10u32, 0, 0, 0];
        update_balance_bias(&mut bias, &loads, 0.1, 0.1);
        assert!(bias[0] < 0.0, "overloaded expert bias should drop");
        assert!(bias[1] > 0.0, "underloaded expert bias should rise");
        loads = [2, 2, 2, 2];
        update_balance_bias(&mut bias, &loads, 0.1, 0.1);
        // At exact average, nothing changes.
        assert_eq!(bias[0], -0.1);
    }

    #[test]
    fn balancing_improves_load_entropy_over_time() {
        let mut rng = Rng::new(2025);
        let experts = 8usize;
        let k = 2usize;
        let tokens = 512usize;
        // Tokens prefer experts non-uniformly: experts 0..3 have a large bonus.
        let mut affinities = Vec::with_capacity(tokens);
        for _ in 0..tokens {
            let mut row: Vec<f32> = (0..experts).map(|_| rng.normal() * 0.4).collect();
            for e in 0..3 {
                row[e] += 1.5;
            }
            affinities.push(row);
        }
        let mut bias = vec![0.0f32; experts];
        let initial = simulate_loads(&affinities, &bias, k, experts);
        let initial_entropy = load_entropy(&initial);
        let mut final_loads = initial.clone();
        for _ in 0..400 {
            final_loads = simulate_loads(&affinities, &bias, k, experts);
            update_balance_bias(&mut bias, &final_loads, 0.01, 0.05);
        }
        let final_entropy = load_entropy(&final_loads);
        assert!(
            final_entropy > initial_entropy + 0.1,
            "entropy did not improve: {initial_entropy} -> {final_entropy}"
        );
        let total: u32 = final_loads.iter().sum();
        assert_eq!(total, (tokens * k) as u32);
    }
}
