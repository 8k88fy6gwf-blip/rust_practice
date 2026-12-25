//! Project 88: Distributed Object Store with Erasure Coding
//!
//! Pure-`std` Galois Field GF(2^8) arithmetic (polynomial `0x11d`) and
//! two-parity (RAID-6 style P/Q) erasure coding capable of recovering any 2 lost shards.

/// Addition in GF(2^8) (bitwise XOR).
pub fn gf_add(a: u8, b: u8) -> u8 {
    let _ = (a, b);
    todo!("return a ^ b")
}

/// Multiplication in GF(2^8) modulo irreducible polynomial `0x11d`.
pub fn gf_mul(a: u8, b: u8) -> u8 {
    let _ = (a, b);
    todo!("carryless multiply mod 0x11d")
}

/// Multiplicative inverse in GF(2^8) using exponentiation (`a^254`).
/// Returns `None` for `0`.
pub fn gf_inv(a: u8) -> Option<u8> {
    let _ = a;
    todo!("compute a^254 in GF(2^8)")
}

/// Computes RAID-6 style parity shards `(P, Q)` over `data` shards of equal length.
/// `P[i] = xor_j data[j][i]`, `Q[i] = xor_j gf_mul(gf_pow2(j), data[j][i])`.
pub fn compute_parity(data: &[Vec<u8>]) -> (Vec<u8>, Vec<u8>) {
    let _ = data;
    todo!("compute P and Q parity shards in GF(2^8)")
}

/// Reconstructs up to two missing data shards (marked `None`) using `p` and `q` parity shards.
pub fn recover_data_shards(
    shards: &mut [Option<Vec<u8>>],
    p: &[u8],
    q: &[u8],
) -> Result<(), &'static str> {
    let _ = (shards, p, q);
    todo!("solve 1- or 2-erasure linear system over GF(2^8)")
}
