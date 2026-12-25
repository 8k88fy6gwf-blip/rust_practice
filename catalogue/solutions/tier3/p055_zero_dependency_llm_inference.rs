//! Project 55: Zero-Dependency LLM Inference Engine (GGUF)

pub const Q8_0_BLOCK_SIZE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockQ8_0 {
    pub scale: f32,
    pub quants: [i8; Q8_0_BLOCK_SIZE],
}

/// Quantizes `input` into `Q8_0` blocks of 32 elements (zero-padding trailing block).
pub fn quantize_q8_0(input: &[f32]) -> Vec<BlockQ8_0> {
    let mut blocks = Vec::new();
    for chunk in input.chunks(Q8_0_BLOCK_SIZE) {
        let max_abs = chunk.iter().map(|v| v.abs()).fold(0.0_f32, f32::max);
        let scale = if max_abs == 0.0 { 0.0 } else { max_abs / 127.0 };
        let inv = if scale == 0.0 { 0.0 } else { 1.0 / scale };
        let mut quants = [0_i8; Q8_0_BLOCK_SIZE];
        for (dst, &val) in quants.iter_mut().zip(chunk.iter()) {
            *dst = (val * inv).round().clamp(-127.0, 127.0) as i8;
        }
        blocks.push(BlockQ8_0 { scale, quants });
    }
    blocks
}

/// Dequantizes `Q8_0` blocks back to `f32` values.
pub fn dequantize_q8_0(blocks: &[BlockQ8_0]) -> Vec<f32> {
    let mut out = Vec::with_capacity(blocks.len() * Q8_0_BLOCK_SIZE);
    for b in blocks {
        for &q in &b.quants {
            out.push(q as f32 * b.scale);
        }
    }
    out
}

/// Root-mean-square layer normalization: `x[i] * weight[i] / sqrt(mean(x^2) + eps)`.
pub fn rms_norm(x: &[f32], weight: &[f32], eps: f32) -> Vec<f32> {
    assert_eq!(x.len(), weight.len(), "input and weight lengths must match");
    if x.is_empty() {
        return Vec::new();
    }
    let mean_sq = x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32;
    let inv_rms = 1.0 / (mean_sq + eps).sqrt();
    x.iter()
        .zip(weight.iter())
        .map(|(&v, &w)| v * inv_rms * w)
        .collect()
}

/// Matrix-vector product where matrix rows are stored in quantized `Q8_0` blocks.
pub fn matvec_q8_0(rows: &[Vec<BlockQ8_0>], x: &[f32]) -> Vec<f32> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut acc = 0.0_f32;
        for (b_idx, block) in row.iter().enumerate() {
            let base = b_idx * Q8_0_BLOCK_SIZE;
            if base >= x.len() {
                break;
            }
            let x_slice = &x[base..(base + Q8_0_BLOCK_SIZE).min(x.len())];
            let mut block_sum = 0.0_f32;
            for (&q, &xv) in block.quants.iter().zip(x_slice.iter()) {
                block_sum += q as f32 * xv;
            }
            acc += block_sum * block.scale;
        }
        out.push(acc);
    }
    out
}
