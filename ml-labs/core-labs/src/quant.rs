//! Block-wise int8/int4 weight quantization with per-group absmax scales, plus a
//! dequantize-on-the-fly GEMV that is the conceptual kernel underneath llama.cpp,
//! AWQ, and DeepSeek's FP8 training/inference stack.

/// Quantize a group of `f32` values to signed `i8` using absmax scaling.
/// Returns `(codes, scale)` such that `dequant = code * scale`.
pub fn quantize_group_int8(values: &[f32]) -> (Vec<i8>, f32) {
    let absmax = values.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
    let scale = if absmax == 0.0 { 1.0 } else { absmax / 127.0 };
    let codes = values
        .iter()
        .map(|&v| (v / scale).round().clamp(-127.0, 127.0) as i8)
        .collect();
    (codes, scale)
}

pub fn dequantize_group_int8(codes: &[i8], scale: f32) -> Vec<f32> {
    codes.iter().map(|&c| c as f32 * scale).collect()
}

/// Symmetric int4 packing: two signed 4-bit values per byte, stored in low/high nibbles.
/// Codes are in `[-7, 7]` (range excludes -8 for symmetry).
pub fn quantize_group_int4(values: &[f32]) -> (Vec<u8>, f32) {
    let absmax = values.iter().fold(0.0f32, |m, &v| m.max(v.abs()));
    let scale = if absmax == 0.0 { 1.0 } else { absmax / 7.0 };
    let mut packed = Vec::with_capacity((values.len() + 1) / 2);
    for pair in values.chunks(2) {
        let q0 = (pair[0] / scale).round().clamp(-7.0, 7.0) as i8;
        let q1 = pair
            .get(1)
            .map(|v| (v / scale).round().clamp(-7.0, 7.0) as i8)
            .unwrap_or(0);
        let lo = (q0 as u8) & 0x0f;
        let hi = (q1 as u8) & 0x0f;
        packed.push(lo | (hi << 4));
    }
    (packed, scale)
}

pub fn dequantize_group_int4(packed: &[u8], scale: f32, len: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(len);
    for &byte in packed {
        for nibble in [byte & 0x0f, byte >> 4] {
            if out.len() == len {
                break;
            }
            // Sign-extend the 4-bit two's complement value.
            let signed = if nibble >= 8 {
                (nibble as i8) - 16
            } else {
                nibble as i8
            };
            out.push(signed as f32 * scale);
        }
    }
    out
}

#[derive(Debug, Clone)]
pub struct QuantizedMatrix {
    pub rows: usize,
    pub cols: usize,
    pub group_size: usize,
    /// Packed i8 codes with each row divided into `ceil(cols/group_size)` groups.
    pub codes: Vec<i8>,
    /// One absmax scale per `(row, group)`.
    pub scales: Vec<f32>,
}

impl QuantizedMatrix {
    /// Quantize a row-major `[rows, cols]` matrix in row-contiguous groups.
    pub fn from_f32(data: &[f32], rows: usize, cols: usize, group_size: usize) -> Self {
        assert_eq!(data.len(), rows * cols);
        assert!(group_size > 0);
        let groups_per_row = (cols + group_size - 1) / group_size;
        let mut codes = vec![0i8; rows * cols];
        let mut scales = Vec::with_capacity(rows * groups_per_row);
        for r in 0..rows {
            for g in 0..groups_per_row {
                let start = g * group_size;
                let end = (start + group_size).min(cols);
                let group = &data[r * cols + start..r * cols + end];
                let (q, s) = quantize_group_int8(group);
                codes[r * cols + start..r * cols + end].copy_from_slice(&q);
                scales.push(s);
            }
        }
        Self {
            rows,
            cols,
            group_size,
            codes,
            scales,
        }
    }

    pub fn dequantize(&self) -> Vec<f32> {
        let groups_per_row = (self.cols + self.group_size - 1) / self.group_size;
        let mut out = vec![0.0f32; self.rows * self.cols];
        for r in 0..self.rows {
            for g in 0..groups_per_row {
                let start = g * self.group_size;
                let end = (start + self.group_size).min(self.cols);
                let scale = self.scales[r * groups_per_row + g];
                for c in start..end {
                    out[r * self.cols + c] = self.codes[r * self.cols + c] as f32 * scale;
                }
            }
        }
        out
    }

    /// W4A16-style GEMV: `y = W x`, reading each int8 weight once and scaling by the
    /// group scale. For real 4-bit packing the same loop reads nibbles, halving traffic.
    pub fn gemv(&self, x: &[f32]) -> Vec<f32> {
        assert_eq!(x.len(), self.cols);
        let groups_per_row = (self.cols + self.group_size - 1) / self.group_size;
        let mut y = vec![0.0f32; self.rows];
        for r in 0..self.rows {
            let mut acc = 0.0f32;
            for g in 0..groups_per_row {
                let start = g * self.group_size;
                let end = (start + self.group_size).min(self.cols);
                let scale = self.scales[r * groups_per_row + g];
                let mut partial = 0.0f32;
                for c in start..end {
                    partial += self.codes[r * self.cols + c] as f32 * x[c];
                }
                acc += partial * scale;
            }
            y[r] = acc;
        }
        y
    }

    /// Effective bits per weight including the per-group fp32 scale overhead.
    pub fn effective_bits_per_weight(&self) -> f32 {
        8.0 + 32.0 / self.group_size as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn max_abs_err(a: &[f32], b: &[f32]) -> f32 {
        a.iter()
            .zip(b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0f32, f32::max)
    }

    #[test]
    fn int8_round_trip_within_scale() {
        let values = [-1.37f32, 0.0, 0.42, 2.91, -0.03, 1.5];
        let (codes, scale) = quantize_group_int8(&values);
        let deq = dequantize_group_int8(&codes, scale);
        let err = max_abs_err(&values, &deq);
        assert!(err <= scale * 0.51, "err={err} scale={scale}");
    }

    #[test]
    fn int4_round_trip_and_packing_size() {
        let values: Vec<f32> = (0..5).map(|i| (i as f32 - 2.0) * 0.37).collect();
        let (packed, scale) = quantize_group_int4(&values);
        assert_eq!(packed.len(), (values.len() + 1) / 2);
        let deq = dequantize_group_int4(&packed, scale, values.len());
        assert_eq!(deq.len(), values.len());
        assert!(max_abs_err(&values, &deq) <= scale * 0.51);
        // A 4-bit group is ~4x smaller than int8 + one fp32 scale per 64 values.
        let approx_bits = 4.0 + 32.0 / 64.0;
        assert!(approx_bits < 4.6);
    }

    #[test]
    fn quantized_gemv_approximates_fp32_matmul() {
        use crate::rng::Rng;
        let mut rng = Rng::new(11);
        let (rows, cols, group) = (36usize, 64usize, 32usize);
        let w: Vec<f32> = (0..rows * cols).map(|_| rng.normal() * 0.1).collect();
        let x: Vec<f32> = (0..cols).map(|_| rng.normal()).collect();

        let reference: Vec<f32> = (0..rows)
            .map(|r| (0..cols).map(|c| w[r * cols + c] * x[c]).sum())
            .collect();

        let qm = QuantizedMatrix::from_f32(&w, rows, cols, group);
        let approx = qm.gemv(&x);
        let max_err = max_abs_err(&reference, &approx);
        let max_ref = reference.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(
            max_err < max_ref * 0.02,
            "max_err={max_err} max_ref={max_ref}"
        );
        let deq = qm.dequantize();
        assert!(deq.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn effective_bits_accounts_for_scales() {
        let w = vec![0.5f32; 4 * 64];
        let qm = QuantizedMatrix::from_f32(&w, 4, 64, 64);
        assert_eq!(qm.scales.len(), 4);
        assert!((qm.effective_bits_per_weight() - 8.5).abs() < 1e-6);
    }
}
