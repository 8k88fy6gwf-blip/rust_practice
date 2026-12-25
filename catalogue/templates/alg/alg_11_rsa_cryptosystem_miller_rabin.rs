//! ALG-11: Miller-Rabin Deterministic 64-Bit Primality & Modular Arithmetic.
//!
//! Pure-`std` `u64` modular arithmetic backed by `u128`/`i128` intermediates
//! and deterministic Miller-Rabin primality testing valid for all 64-bit
//! unsigned integers.

/// Compute `(a * b) mod modulus` without overflow using `u128`.
pub fn mod_mul(a: u64, b: u64, modulus: u64) -> u64 {
    let _ = (a, b, modulus);
    todo!()
}

/// Compute `base^exp mod modulus` via binary exponentiation.
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    let _ = (base, exp, modulus);
    todo!()
}

/// Compute the modular multiplicative inverse of `a` modulo `modulus`, or
/// `None` if `gcd(a, modulus) != 1` (or `modulus <= 1`).
pub fn mod_inv(a: u64, modulus: u64) -> Option<u64> {
    let _ = (a, modulus);
    todo!()
}

/// Deterministic Miller-Rabin primality test exact for every `u64`.
pub fn is_prime_u64(n: u64) -> bool {
    let _ = n;
    todo!()
}
