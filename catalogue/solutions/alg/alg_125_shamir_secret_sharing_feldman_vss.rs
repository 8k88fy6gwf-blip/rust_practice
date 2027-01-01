//! Shamir threshold secret sharing over the Mersenne prime 2^61-1 and
//! Feldman verifiable secret sharing commitments.

const P: u64 = 2_305_843_009_213_693_951; // 2^61 - 1

fn mul_mod(a: u64, b: u64) -> u64 { ((a as u128 * b as u128) % P as u128) as u64 }
fn add_mod(a: u64, b: u64) -> u64 { ((a as u128 + b as u128) % P as u128) as u64 }
fn sub_mod(a: u64, b: u64) -> u64 { ((a as u128 + P as u128 - b as u128 % P as u128) % P as u128) as u64 }
pub fn pow_mod(mut base: u64, mut exp: u64) -> u64 {
    let mut result = 1u64;
    base %= P;
    while exp > 0 {
        if exp & 1 == 1 { result = mul_mod(result, base); }
        base = mul_mod(base, base);
        exp >>= 1;
    }
    result
}
pub fn inv_mod(a: u64) -> u64 { pow_mod(a, P - 2) }

fn splitmix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Share { pub x: u64, pub y: u64 }

pub fn evaluate_polynomial(coeffs: &[u64], x: u64) -> u64 {
    let mut acc = 0u64;
    for &c in coeffs.iter().rev() { acc = add_mod(mul_mod(acc, x % P), c % P); }
    acc
}

pub fn split_with_coefficients(secret: u64, coeffs: &[u64], shares: usize) -> Vec<Share> {
    assert!(!coeffs.is_empty() && coeffs[0] == secret % P && shares >= 1 && shares < P as usize);
    (1..=shares as u64).map(|x| Share { x, y: evaluate_polynomial(coeffs, x) }).collect()
}

pub fn split_secret(secret: u64, threshold: usize, shares: usize, seed: u64) -> Vec<Share> {
    assert!(threshold >= 1 && shares >= threshold && secret < P);
    let mut coeffs = vec![secret];
    for i in 1..threshold {
        coeffs.push((splitmix(seed ^ (i as u64 * 0x9e3779b97f4a7c15)) % P).max(1));
    }
    split_with_coefficients(secret, &coeffs, shares)
}

pub fn combine_shares(shares: &[Share]) -> Option<u64> {
    if shares.is_empty() { return None; }
    for i in 0..shares.len() {
        for j in i + 1..shares.len() {
            if shares[i].x == shares[j].x || shares[i].x == 0 { return None; }
        }
    }
    let mut secret = 0u64;
    for (i, a) in shares.iter().enumerate() {
        let mut num = 1u64;
        let mut den = 1u64;
        for (j, b) in shares.iter().enumerate() {
            if i == j { continue; }
            num = mul_mod(num, sub_mod(0, b.x % P));
            den = mul_mod(den, sub_mod(a.x % P, b.x % P));
        }
        secret = add_mod(secret, mul_mod(a.y % P, mul_mod(num, inv_mod(den))));
    }
    Some(secret)
}

pub fn feldman_commit(coeffs: &[u64], generator: u64) -> Vec<u64> {
    coeffs.iter().map(|&c| pow_mod(generator, c % (P - 1))).collect()
}

pub fn verify_share(share: &Share, commitments: &[u64], generator: u64) -> bool {
    let lhs = pow_mod(generator, share.y % (P - 1));
    let mut rhs = 1u64;
    let mut xp = 1u64;
    for &c in commitments {
        rhs = mul_mod(rhs, pow_mod(c, xp));
        xp = mul_mod(xp, share.x % P);
    }
    lhs == rhs
}
