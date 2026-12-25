//! ALG-19: FlashAttention (IO-Aware Tiled Exact Attention) — Reference Solution.

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

pub fn naive_attention(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq_len: usize,
    head_dim: usize,
    causal: bool,
) -> Vec<f64> {
    let expected = seq_len * head_dim;
    assert_eq!(q.len(), expected);
    assert_eq!(k.len(), expected);
    assert_eq!(v.len(), expected);

    let scale = 1.0 / (head_dim as f64).sqrt();
    let mut out = vec![0.0; expected];
    let mut scores = vec![0.0; seq_len];

    for i in 0..seq_len {
        let q_row = &q[i * head_dim..(i + 1) * head_dim];
        let mut row_max = f64::NEG_INFINITY;
        for (j, s) in scores.iter_mut().enumerate() {
            if causal && j > i {
                *s = f64::NEG_INFINITY;
            } else {
                let k_row = &k[j * head_dim..(j + 1) * head_dim];
                *s = dot(q_row, k_row) * scale;
                row_max = row_max.max(*s);
            }
        }

        let mut denom = 0.0;
        for s in scores.iter_mut() {
            if s.is_finite() {
                *s = (*s - row_max).exp();
                denom += *s;
            } else {
                *s = 0.0;
            }
        }

        let out_row = &mut out[i * head_dim..(i + 1) * head_dim];
        for (j, &w) in scores.iter().enumerate() {
            if w > 0.0 {
                let v_row = &v[j * head_dim..(j + 1) * head_dim];
                let p = w / denom;
                for (o, &vj) in out_row.iter_mut().zip(v_row.iter()) {
                    *o += p * vj;
                }
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)]
pub fn flash_attention_tiled(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq_len: usize,
    head_dim: usize,
    block_q: usize,
    block_kv: usize,
    causal: bool,
) -> Vec<f64> {
    let expected = seq_len * head_dim;
    assert_eq!(q.len(), expected);
    assert_eq!(k.len(), expected);
    assert_eq!(v.len(), expected);
    assert!(block_q > 0 && block_kv > 0);

    let scale = 1.0 / (head_dim as f64).sqrt();
    let mut out = vec![0.0; expected];

    // Process Q in tiles of `block_q` rows.
    for q_start in (0..seq_len).step_by(block_q) {
        let q_end = (q_start + block_q).min(seq_len);
        let q_rows = q_end - q_start;

        // Per-row running online-softmax statistics.
        let mut m_run = vec![f64::NEG_INFINITY; q_rows];
        let mut l_run = vec![0.0; q_rows];
        let mut o_acc = vec![0.0; q_rows * head_dim];

        // Stream over K/V tiles of `block_kv` rows without allocating N x N.
        let kv_limit = if causal { q_end } else { seq_len };
        for kv_start in (0..kv_limit).step_by(block_kv) {
            let kv_end = (kv_start + block_kv).min(kv_limit);

            for r in 0..q_rows {
                let i = q_start + r;
                if causal && kv_start > i {
                    continue;
                }
                let q_row = &q[i * head_dim..(i + 1) * head_dim];

                // Compute tile max over unmasked entries.
                let mut m_tile = f64::NEG_INFINITY;
                for j in kv_start..kv_end {
                    if causal && j > i {
                        continue;
                    }
                    let k_row = &k[j * head_dim..(j + 1) * head_dim];
                    m_tile = m_tile.max(dot(q_row, k_row) * scale);
                }
                if !m_tile.is_finite() {
                    continue;
                }

                let m_new = m_run[r].max(m_tile);
                let alpha = if m_run[r].is_finite() {
                    (m_run[r] - m_new).exp()
                } else {
                    0.0
                };

                // Rescale previous accumulator and running normalizer.
                let o_row = &mut o_acc[r * head_dim..(r + 1) * head_dim];
                for o in o_row.iter_mut() {
                    *o *= alpha;
                }
                let mut l_new = l_run[r] * alpha;

                // Accumulate current tile's contribution.
                for j in kv_start..kv_end {
                    if causal && j > i {
                        continue;
                    }
                    let k_row = &k[j * head_dim..(j + 1) * head_dim];
                    let p = (dot(q_row, k_row) * scale - m_new).exp();
                    l_new += p;
                    let v_row = &v[j * head_dim..(j + 1) * head_dim];
                    for (o, &vj) in o_row.iter_mut().zip(v_row.iter()) {
                        *o += p * vj;
                    }
                }

                m_run[r] = m_new;
                l_run[r] = l_new;
            }
        }

        // Normalize tile outputs once and write back.
        for r in 0..q_rows {
            let i = q_start + r;
            let inv_l = 1.0 / l_run[r];
            for d in 0..head_dim {
                out[i * head_dim + d] = o_acc[r * head_dim + d] * inv_l;
            }
        }
    }
    out
}
