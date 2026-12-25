//! Project 55: Zero-Dependency LLM Inference Engine (GGUF)
//!
//! Quantized `Q8_0` block quantization/dequantization, RMSNorm, and
//! on-the-fly quantized matrix-vector multiplication.

pub const Q8_0_BLOCK_SIZE: usize = 32;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockQ8_0 {
    pub scale: f32,
    pub quants: [i8; Q8_0_BLOCK_SIZE],
}

/// Quantizes `input` into `Q8_0` blocks of 32 elements (zero-padding trailing block).
pub fn quantize_q8_0(input: &[f32]) -> Vec<BlockQ8_0> {
    let _ = input;
    todo!("compute per-block absmax scale and round to i8")
}

/// Dequantizes `Q8_0` blocks back to `f32` values.
pub fn dequantize_q8_0(blocks: &[BlockQ8_0]) -> Vec<f32> {
    let _ = blocks;
    todo!("multiply each i8 quant by block scale")
}

/// Root-mean-square layer normalization: `x[i] * weight[i] / sqrt(mean(x^2) + eps)`.
pub fn rms_norm(x: &[f32], weight: &[f32], eps: f32) -> Vec<f32> {
    let _ = (x, weight, eps);
    todo!("implement RMSNorm")
}

/// Matrix-vector product where matrix rows are stored in quantized `Q8_0` blocks.
pub fn matvec_q8_0(rows: &[Vec<BlockQ8_0>], x: &[f32]) -> Vec<f32> {
    let _ = (rows, x);
    todo!("compute dot product on the fly without unpacking full matrix")
}
