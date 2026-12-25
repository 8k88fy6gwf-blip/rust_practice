//! Project 90: Zero-Knowledge Proof (zk-SNARK / STARK) System
//!
//! Pure-`std` finite-field arithmetic modulo the NTT-friendly prime `998_244_353`
//! (primitive root `3`), iterative Cooley-Tukey NTT, and fast polynomial multiplication.

/// NTT-friendly prime modulus: `119 * 2^23 + 1`.
pub const MOD: u64 = 998_244_353;
/// Primitive root modulo `MOD`.
pub const PRIMITIVE_ROOT: u64 = 3;

pub fn mod_add(a: u64, b: u64) -> u64 {
    let _ = (a, b);
    todo!("return (a + b) % MOD")
}

pub fn mod_sub(a: u64, b: u64) -> u64 {
    let _ = (a, b);
    todo!("return (a + MOD - b) % MOD")
}

pub fn mod_mul(a: u64, b: u64) -> u64 {
    let _ = (a, b);
    todo!("return (a * b) % MOD without u64 overflow")
}

pub fn mod_pow(base: u64, exp: u64) -> u64 {
    let _ = (base, exp);
    todo!("binary exponentiation modulo MOD")
}

pub fn mod_inv(a: u64) -> u64 {
    let _ = a;
    todo!("Fermat inverse mod_pow(a, MOD - 2)")
}

/// In-place iterative Cooley-Tukey Number Theoretic Transform.
/// `buf.len()` must be a power of two.
pub fn ntt(buf: &mut [u64], invert: bool) {
    let _ = (buf, invert);
    todo!("bit-reversal permutation and butterfly layers")
}

/// Multiplies two polynomials over `GF(MOD)` using the NTT.
pub fn poly_mul_ntt(a: &[u64], b: &[u64]) -> Vec<u64> {
    let _ = (a, b);
    todo!("pad to power of two, transform, pointwise mul, inverse transform")
}
