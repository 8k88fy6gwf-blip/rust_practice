//! ALG-21: Gradient Boosted Decision Trees (XGBoost / LightGBM).
//!
//! Pure-`std` implementation of XGBoost's regularized second-order leaf weight,
//! split-gain scorer (with L1 `alpha` and L2 `lambda` penalties), and quantile
//! histogram best-split finder.

/// Accumulated gradient and Hessian statistics for a node or histogram bin.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct GradHess {
    pub grad: f64,
    pub hess: f64,
}

impl GradHess {
    pub fn new(grad: f64, hess: f64) -> Self {
        Self { grad, hess }
    }

    pub fn add(&self, other: GradHess) -> GradHess {
        GradHess {
            grad: self.grad + other.grad,
            hess: self.hess + other.hess,
        }
    }

    pub fn sub(&self, other: GradHess) -> GradHess {
        GradHess {
            grad: self.grad - other.grad,
            hess: self.hess - other.hess,
        }
    }
}

/// Regularization hyperparameters for XGBoost-style split evaluation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitConfig {
    /// L2 regularization term on leaf weights (`lambda >= 0`).
    pub lambda: f64,
    /// L1 regularization term on leaf weights (`alpha >= 0`).
    pub alpha: f64,
    /// Minimum loss reduction required to make a split (`gamma >= 0`).
    pub gamma: f64,
    /// Minimum sum of instance weight (Hessian) needed in a child.
    pub min_child_hess: f64,
}

impl Default for SplitConfig {
    fn default() -> Self {
        Self {
            lambda: 1.0,
            alpha: 0.0,
            gamma: 0.0,
            min_child_hess: 1.0,
        }
    }
}

/// Result of selecting the optimal split across a feature histogram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplitCandidate {
    /// Bins `0..=bin_index` go to the left child; `bin_index + 1..` go right.
    pub bin_index: usize,
    /// Net split gain after subtracting `gamma`.
    pub gain: f64,
    pub left_weight: f64,
    pub right_weight: f64,
}

#[inline]
fn threshold_l1(g: f64, alpha: f64) -> f64 {
    if g > alpha {
        g - alpha
    } else if g < -alpha {
        g + alpha
    } else {
        0.0
    }
}

/// Compute the optimal leaf weight `w*` with L1 soft-thresholding (`alpha`) and
/// L2 penalty (`lambda`).
pub fn leaf_weight(stats: GradHess, lambda: f64, alpha: f64) -> f64 {
    let denom = stats.hess + lambda;
    if denom <= 0.0 {
        return 0.0;
    }
    -threshold_l1(stats.grad, alpha) / denom
}

/// Compute the regularized node score (negated optimal loss contribution * 2).
pub fn node_score(stats: GradHess, lambda: f64, alpha: f64) -> f64 {
    let denom = stats.hess + lambda;
    if denom <= 0.0 {
        return 0.0;
    }
    let t = threshold_l1(stats.grad, alpha);
    (t * t) / denom
}

/// Compute XGBoost split gain: `0.5 * (score_L + score_R - score_total) - gamma`.
/// Returns `None` if either child violates `min_child_hess`.
pub fn split_gain(left: GradHess, right: GradHess, cfg: &SplitConfig) -> Option<f64> {
    if left.hess < cfg.min_child_hess || right.hess < cfg.min_child_hess {
        return None;
    }
    let total = left.add(right);
    let gain = 0.5
        * (node_score(left, cfg.lambda, cfg.alpha)
            + node_score(right, cfg.lambda, cfg.alpha)
            - node_score(total, cfg.lambda, cfg.alpha))
        - cfg.gamma;
    Some(gain)
}

/// Build an ordered histogram of `num_bins` bins from feature values and
/// per-sample `(grad, hess)` pairs, returning `(bin_edges, bins)`.
pub fn build_histogram(
    values: &[f64],
    stats: &[GradHess],
    num_bins: usize,
) -> (Vec<f64>, Vec<GradHess>) {
    assert_eq!(values.len(), stats.len(), "values and stats length mismatch");
    if values.is_empty() || num_bins == 0 {
        return (Vec::new(), Vec::new());
    }
    let mut min_v = f64::INFINITY;
    let mut max_v = f64::NEG_INFINITY;
    for &v in values {
        if v < min_v {
            min_v = v;
        }
        if v > max_v {
            max_v = v;
        }
    }
    if (max_v - min_v).abs() <= f64::EPSILON {
        let total = stats.iter().copied().fold(GradHess::default(), |a, b| a.add(b));
        return (vec![max_v], vec![total]);
    }
    let width = (max_v - min_v) / num_bins as f64;
    let edges: Vec<f64> = (1..=num_bins).map(|i| min_v + width * i as f64).collect();
    let mut bins = vec![GradHess::default(); num_bins];
    for (&v, &s) in values.iter().zip(stats.iter()) {
        let raw = ((v - min_v) / width).floor() as isize;
        let idx = raw.clamp(0, (num_bins - 1) as isize) as usize;
        bins[idx] = bins[idx].add(s);
    }
    (edges, bins)
}

/// Scan a feature histogram and return the split with maximum positive gain.
pub fn find_best_split(bins: &[GradHess], cfg: &SplitConfig) -> Option<SplitCandidate> {
    if bins.len() < 2 {
        return None;
    }
    let total = bins.iter().copied().fold(GradHess::default(), |a, b| a.add(b));
    let mut left = GradHess::default();
    let mut best: Option<SplitCandidate> = None;

    for (i, &bin) in bins.iter().enumerate().take(bins.len() - 1) {
        left = left.add(bin);
        let right = total.sub(left);
        if let Some(gain) = split_gain(left, right, cfg) {
            if gain > 0.0 && best.map_or(true, |b| gain > b.gain) {
                best = Some(SplitCandidate {
                    bin_index: i,
                    gain,
                    left_weight: leaf_weight(left, cfg.lambda, cfg.alpha),
                    right_weight: leaf_weight(right, cfg.lambda, cfg.alpha),
                });
            }
        }
    }
    best
}

/// Find the best `(feature_index, SplitCandidate)` across multiple feature histograms.
pub fn find_best_split_all(
    histograms: &[Vec<GradHess>],
    cfg: &SplitConfig,
) -> Option<(usize, SplitCandidate)> {
    let mut best: Option<(usize, SplitCandidate)> = None;
    for (feat_idx, bins) in histograms.iter().enumerate() {
        if let Some(cand) = find_best_split(bins, cfg) {
            if best.map_or(true, |(_, b)| cand.gain > b.gain) {
                best = Some((feat_idx, cand));
            }
        }
    }
    best
}
