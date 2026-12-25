//! ALG-29: Baseline JPEG Encoder & Decoder (2D DCT).
//!
//! Pure-`std` 8×8 2D DCT-II, inverse IDCT-III, and JPEG zigzag scan / unscan.

use std::f64::consts::PI;

/// Standard JPEG 8×8 zigzag index order (maps zigzag position -> row-major index).
pub const ZIGZAG_ORDER: [usize; 64] = [
    0, 1, 8, 16, 9, 2, 3, 10,
    17, 24, 32, 25, 18, 11, 4, 5,
    12, 19, 26, 33, 40, 48, 41, 34,
    27, 20, 13, 6, 7, 14, 21, 28,
    35, 42, 49, 56, 57, 50, 43, 36,
    29, 22, 15, 23, 30, 37, 44, 51,
    58, 59, 52, 45, 38, 31, 39, 46,
    53, 60, 61, 54, 47, 55, 62, 63,
];

#[inline]
fn alpha(k: usize) -> f64 {
    if k == 0 {
        std::f64::consts::FRAC_1_SQRT_2
    } else {
        1.0
    }
}

/// Compute the orthonormal 8×8 2D Type-II Discrete Cosine Transform.
pub fn dct2_8x8(block: &[f64; 64]) -> [f64; 64] {
    let mut out = [0.0; 64];
    for u in 0..8 {
        let au = alpha(u);
        for v in 0..8 {
            let av = alpha(v);
            let mut sum = 0.0;
            for x in 0..8 {
                let cx = ((2 * x + 1) as f64 * u as f64 * PI / 16.0).cos();
                for y in 0..8 {
                    let cy = ((2 * y + 1) as f64 * v as f64 * PI / 16.0).cos();
                    sum += block[x * 8 + y] * cx * cy;
                }
            }
            out[u * 8 + v] = 0.25 * au * av * sum;
        }
    }
    out
}

/// Compute the orthonormal 8×8 2D Type-III Inverse Discrete Cosine Transform.
pub fn idct2_8x8(coeffs: &[f64; 64]) -> [f64; 64] {
    let mut out = [0.0; 64];
    for x in 0..8 {
        for y in 0..8 {
            let mut sum = 0.0;
            for u in 0..8 {
                let au = alpha(u);
                let cx = ((2 * x + 1) as f64 * u as f64 * PI / 16.0).cos();
                for v in 0..8 {
                    let av = alpha(v);
                    let cy = ((2 * y + 1) as f64 * v as f64 * PI / 16.0).cos();
                    sum += au * av * coeffs[u * 8 + v] * cx * cy;
                }
            }
            out[x * 8 + y] = 0.25 * sum;
        }
    }
    out
}

/// Reorder an 8×8 row-major block into JPEG zigzag scan order.
pub fn zigzag_scan(block: &[f64; 64]) -> [f64; 64] {
    let mut out = [0.0; 64];
    for (dst, &src) in ZIGZAG_ORDER.iter().enumerate() {
        out[dst] = block[src];
    }
    out
}

/// Inverse of `zigzag_scan`: restore a row-major 8×8 block from zigzag order.
pub fn zigzag_unscan(scanned: &[f64; 64]) -> [f64; 64] {
    let mut out = [0.0; 64];
    for (src, &dst) in ZIGZAG_ORDER.iter().enumerate() {
        out[dst] = scanned[src];
    }
    out
}
