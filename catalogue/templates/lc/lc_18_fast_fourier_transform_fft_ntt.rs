//! LC-18: Number Theoretic Transform (NTT) & Polynomial Convolution.
//!
//! Pure-`std` iterative bit-reversal Cooley-Tukey NTT modulo `998_244_353`
//! (primitive root `3`) for exact O(n log n) polynomial multiplication.

/// NTT-friendly prime modulus `119 * 2^23 + 1`.
pub const NTT_MOD: u64 = 998_244_353;

/// Primitive root modulo `NTT_MOD`.
pub const PRIMITIVE_ROOT: u64 = 3;

/// Compute `(base^exp) mod NTT_MOD`.
pub fn mod_pow(base: u64, exp: u64) -> u64 {
    let _ = (base, exp);
    todo!()
}

/// Perform an in-place iterative NTT (or inverse NTT when `invert` is `true`)
/// on `a`, whose length must be a power of two.
pub fn ntt(a: &mut [u64], invert: bool) {
    let _ = (a, invert);
    todo!()
}

/// Multiply two polynomials `a` and `b` modulo `NTT_MOD` in O(n log n) time.
/// Returns an empty vector if either input is empty.
pub fn convolve_mod(a: &[u64], b: &[u64]) -> Vec<u64> {
    let _ = (a, b);
    todo!()
}
