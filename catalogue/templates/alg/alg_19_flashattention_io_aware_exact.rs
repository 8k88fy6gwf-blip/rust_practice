//! ALG-19: FlashAttention (IO-Aware Tiled Exact Attention).
//!
//! Pure-`std` comparison of naive `O(N^2)` scaled dot-product attention and
//! tiled online safe-softmax FlashAttention maintaining running `(m, l, O)`
//! statistics per query row.

/// Naive scaled dot-product attention over row-major matrices `q`, `k`, `v`
/// of shape `[seq_len, head_dim]`.
pub fn naive_attention(
    q: &[f64],
    k: &[f64],
    v: &[f64],
    seq_len: usize,
    head_dim: usize,
    causal: bool,
) -> Vec<f64> {
    let _ = (q, k, v, seq_len, head_dim, causal);
    todo!()
}

/// Tiled exact FlashAttention using online safe-softmax rescaling with tile
/// sizes `block_q` (rows of `Q`) and `block_kv` (rows of `K`/`V`).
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
    let _ = (q, k, v, seq_len, head_dim, block_q, block_kv, causal);
    todo!()
}
