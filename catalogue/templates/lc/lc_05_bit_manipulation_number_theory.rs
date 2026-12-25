//! LC-05: Bit Manipulation & Number Theory Primitives.
//!
//! Pure-`std` bit intrinsics, prime sieving, and overflow-safe modular math.

/// Find the unique value when every other element appears exactly twice.
pub fn single_number_xor(nums: &[i64]) -> i64 {
    let _ = nums;
    todo!()
}

/// Return all prime numbers `<= limit` in ascending order using the Sieve of
/// Eratosthenes.
pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize> {
    let _ = limit;
    todo!()
}

/// Compute `(base^exp) mod modulus` without overflow using `u128` intermediates.
/// Returns `0` when `modulus == 1`.
pub fn mod_pow(base: u64, exp: u64, modulus: u64) -> u64 {
    let _ = (base, exp, modulus);
    todo!()
}

/// Compute the greatest common divisor using Euclid's algorithm.
pub fn gcd(a: u64, b: u64) -> u64 {
    let _ = (a, b);
    todo!()
}

/// Return a vector `ans` of length `n + 1` where `ans[i]` is the popcount of `i`.
pub fn count_set_bits_range(n: u32) -> Vec<u32> {
    let _ = n;
    todo!()
}
