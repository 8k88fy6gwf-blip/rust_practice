//! ALG-33: Strassen Matrix Multiply & Karatsuba BigInt.
//!
//! Pure-`std` Karatsuba divide-and-conquer multiplication over base-10^9
//! little-endian limb vectors, plus exact schoolbook fallback below threshold.

/// Base for each big-integer limb (`1_000_000_000`).
pub const BASE: u64 = 1_000_000_000;

/// Multiply two non-negative big integers represented as little-endian base-`BASE`
/// limb slices using Karatsuba's `O(n^1.585)` recursive algorithm.
pub fn karatsuba_mul(a: &[u64], b: &[u64]) -> Vec<u64> {
    let _ = (a, b);
    todo!()
}

/// Parse a non-negative decimal string into little-endian base-`BASE` limbs.
pub fn parse_decimal(s: &str) -> Vec<u64> {
    let _ = s;
    todo!()
}

/// Format little-endian base-`BASE` limbs as a canonical decimal string.
pub fn format_decimal(limbs: &[u64]) -> String {
    let _ = limbs;
    todo!()
}

/// Convenience helper multiplying two arbitrarily large decimal strings.
pub fn mul_decimal_str(a: &str, b: &str) -> String {
    let _ = (a, b);
    todo!()
}
