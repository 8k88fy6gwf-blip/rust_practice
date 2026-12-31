//! Stage 5 — Scaled dot-product causal self-attention.
//!
//! For each query row `i`: `scores[i][j] = q_i · k_j / sqrt(d)`, mask future keys
//! (`j > i`) to `-inf` for a decoder, softmax each row, and take the weighted
//! average of value rows. This is the whole mechanism in ~30 lines.

/// Numerically stable softmax (subtracts the row maximum). `-inf` entries become 0.
pub fn softmax(logits: &[f64]) -> Vec<f64> {
    if logits.is_empty() {
        return Vec::new();
    }
    let max = logits.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exps: Vec<f64> = logits.iter().map(|&x| (x - max).exp()).collect();
    let sum: f64 = exps.iter().sum();
    if sum == 0.0 || !sum.is_finite() {
        return vec![0.0; logits.len()];
    }
    exps.into_iter().map(|e| e / sum).collect()
}

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Returns `(output, attention_weights)`.
///
/// `q`, `k`, `v` are `n × d` row-major matrices. With `causal = true`, token `i`
/// only attends to tokens `j <= i`.
pub fn attention(
    q: &[Vec<f64>],
    k: &[Vec<f64>],
    v: &[Vec<f64>],
    causal: bool,
) -> (Vec<Vec<f64>>, Vec<Vec<f64>>) {
    let n = q.len();
    assert_eq!(k.len(), n);
    assert_eq!(v.len(), n);
    if n == 0 {
        return (Vec::new(), Vec::new());
    }
    let d = q[0].len();
    assert!(d > 0);
    assert!(k.iter().all(|row| row.len() == d));
    assert!(v.iter().all(|row| row.len() == d));
    let scale = 1.0 / (d as f64).sqrt();

    let mut weights = vec![vec![0.0; n]; n];
    let mut output = vec![vec![0.0; d]; n];

    for i in 0..n {
        let mut scores = vec![f64::NEG_INFINITY; n];
        for j in 0..n {
            if causal && j > i {
                continue;
            }
            scores[j] = dot(&q[i], &k[j]) * scale;
        }
        let row = softmax(&scores);
        for j in 0..n {
            let w = row[j];
            if w != 0.0 {
                for x in 0..d {
                    output[i][x] += w * v[j][x];
                }
            }
        }
        weights[i] = row;
    }
    (output, weights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn softmax_is_normalized_and_numerically_stable() {
        let p = softmax(&[1.0, 2.0, 3.0]);
        assert!((p.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!(p[0] < p[1] && p[1] < p[2]);

        let huge = softmax(&[1000.0, 999.0]);
        assert!(huge.iter().all(|x| x.is_finite()));
        assert!((huge.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!(huge[0] > huge[1]);

        let masked = softmax(&[0.0, f64::NEG_INFINITY]);
        assert!((masked[0] - 1.0).abs() < 1e-12 && masked[1] == 0.0);
        assert!(softmax(&[]).is_empty());
    }

    #[test]
    fn causal_first_token_attends_only_to_itself() {
        let q = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let k = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let v = vec![vec![10.0, 20.0], vec![-5.0, 7.0]];
        let (out, weights) = attention(&q, &k, &v, true);
        assert_eq!(out[0], vec![10.0, 20.0]);
        assert!((weights[0][0] - 1.0).abs() < 1e-12);
        assert_eq!(weights[0][1], 0.0);
        // Row 1 can see both tokens, so it mixes the two values.
        assert!(out[1][0] < 10.0 && out[1][1] > 7.0);
    }

    #[test]
    fn causal_mask_is_strictly_lower_triangular() {
        let q = vec![vec![0.5, -0.2], vec![0.1, 0.8], vec![-0.3, 0.4]];
        let k = vec![vec![0.2, 0.1], vec![0.7, -0.4], vec![0.3, 0.9]];
        let v = vec![
            vec![1.0, 0.0],
            vec![0.0, 1.0],
            vec![2.0, 2.0],
        ];
        let (_out, weights) = attention(&q, &k, &v, true);
        for i in 0..3 {
            let row_sum: f64 = weights[i].iter().sum();
            assert!((row_sum - 1.0).abs() < 1e-12);
            for j in 0..3 {
                if j > i {
                    assert_eq!(weights[i][j], 0.0, "future key leaked at ({i},{j})");
                } else {
                    assert!(weights[i][j] > 0.0);
                }
            }
        }
    }

    #[test]
    fn non_causal_attention_matches_key_similarity() {
        // Self-attention shape: q, k, v all have two rows.
        let q = vec![vec![1.0, 0.0], vec![1.0, 0.0]];
        let k = vec![vec![1.0, 0.0], vec![0.0, 1.0]];
        let v = vec![vec![10.0, 0.0], vec![0.0, 10.0]];
        let (out, weights) = attention(&q, &k, &v, false);
        // Query aligns with key 0, so output leans toward value 0.
        assert!(out[0][0] > out[0][1]);
        assert!(weights[0][0] > weights[0][1]);
        assert!((weights[0].iter().sum::<f64>() - 1.0).abs() < 1e-12);
        // Both identical queries get identical non-causal attention.
        assert_eq!(weights[0], weights[1]);
        assert_eq!(out[0], out[1]);
    }
}
