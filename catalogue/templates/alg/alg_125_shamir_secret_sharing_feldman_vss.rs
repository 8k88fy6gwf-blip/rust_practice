//! Starter for Shamir secret sharing and Feldman VSS.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share { pub x: u64, pub y: u64 }
pub fn pow_mod(base: u64, exp: u64) -> u64 { todo!() }
pub fn inv_mod(a: u64) -> u64 { todo!() }
pub fn evaluate_polynomial(coeffs: &[u64], x: u64) -> u64 { todo!() }
pub fn split_with_coefficients(secret: u64, coeffs: &[u64], shares: usize) -> Vec<Share> { todo!() }
pub fn split_secret(secret: u64, threshold: usize, shares: usize, seed: u64) -> Vec<Share> { todo!() }
pub fn combine_shares(shares: &[Share]) -> Option<u64> { todo!() }
pub fn feldman_commit(coeffs: &[u64], generator: u64) -> Vec<u64> { todo!() }
pub fn verify_share(share: &Share, commitments: &[u64], generator: u64) -> bool { todo!() }
