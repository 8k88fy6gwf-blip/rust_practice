//! Project 104: Distributed Sparse-MoE & Speculative LLM Inference/Training Fabric
//!
//! Pure-`std` Sparse Mixture-of-Experts top-k softmax router, Switch-style
//! load-balancing auxiliary loss, and speculative draft-token verifier.

/// A single routed `(expert_index, normalized_weight)` assignment for one token.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RouteDecision {
    pub expert: usize,
    pub weight: f32,
}

/// Aggregated routing statistics across a token batch.
#[derive(Debug, Clone, PartialEq)]
pub struct MoeBatchStats {
    pub loads: Vec<usize>,
    pub aux_loss: f32,
}

/// Numerically stable softmax over `logits`.
pub fn softmax(logits: &[f32]) -> Vec<f32> {
    if logits.is_empty() {
        return Vec::new();
    }
    let max_l = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let exps: Vec<f32> = logits.iter().map(|&x| (x - max_l).exp()).collect();
    let sum: f32 = exps.iter().sum();
    exps.into_iter().map(|e| e / sum).collect()
}

/// Selects the `top_k` experts with highest logits (ties broken by lower index)
/// and returns softmax weights renormalized over those selected experts.
pub fn route_token(logits: &[f32], top_k: usize) -> Vec<RouteDecision> {
    let k = top_k.min(logits.len());
    if k == 0 {
        return Vec::new();
    }
    let probs = softmax(logits);
    let mut order: Vec<usize> = (0..logits.len()).collect();
    order.sort_by(|&a, &b| {
        logits[b]
            .total_cmp(&logits[a])
            .then_with(|| a.cmp(&b))
    });
    let selected = &order[..k];
    let norm: f32 = selected.iter().map(|&i| probs[i]).sum();
    selected
        .iter()
        .map(|&expert| RouteDecision {
            expert,
            weight: probs[expert] / norm,
        })
        .collect()
}

/// Routes a batch of tokens across `num_experts` and computes per-expert load
/// counts plus the Switch auxiliary load-balancing loss `N * sum(f_i * P_i)`.
pub fn batch_route(
    token_logits: &[Vec<f32>],
    num_experts: usize,
    top_k: usize,
) -> (Vec<Vec<RouteDecision>>, MoeBatchStats) {
    let mut loads = vec![0usize; num_experts];
    let mut mean_probs = vec![0.0f32; num_experts];
    let mut decisions = Vec::with_capacity(token_logits.len());

    for logits in token_logits {
        let p = softmax(logits);
        for (i, &pi) in p.iter().enumerate() {
            mean_probs[i] += pi;
        }
        let d = route_token(logits, top_k);
        for r in &d {
            loads[r.expert] += 1;
        }
        decisions.push(d);
    }

    let n_tokens = token_logits.len().max(1) as f32;
    let total_assignments = (token_logits.len() * top_k.min(num_experts)).max(1) as f32;
    let aux_loss = num_experts as f32
        * (0..num_experts)
            .map(|i| {
                let f_i = loads[i] as f32 / total_assignments;
                let p_i = mean_probs[i] / n_tokens;
                f_i * p_i
            })
            .sum::<f32>();

    (decisions, MoeBatchStats { loads, aux_loss })
}

/// Verifies `draft_tokens` against `target_tokens`, returning the accepted
/// prefix plus one corrective/bonus token from `target_tokens` (if present)
/// along with the count of accepted draft tokens.
pub fn verify_speculative(draft_tokens: &[u32], target_tokens: &[u32]) -> (Vec<u32>, usize) {
    let mut accepted = 0usize;
    while accepted < draft_tokens.len()
        && accepted < target_tokens.len()
        && draft_tokens[accepted] == target_tokens[accepted]
    {
        accepted += 1;
    }
    let mut out = draft_tokens[..accepted].to_vec();
    if accepted < target_tokens.len() {
        out.push(target_tokens[accepted]);
    }
    (out, accepted)
}
