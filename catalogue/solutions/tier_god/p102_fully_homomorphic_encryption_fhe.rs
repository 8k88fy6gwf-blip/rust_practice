//! Project 102: Fully Homomorphic Encryption (FHE) Compute Engine (TFHE / CKKS)
//!
//! Toy Learning-With-Errors (LWE) symmetric encryption, decryption, noise
//! tracking, and additive homomorphic operations over `Z_q`.

/// Parameters for a toy LWE scheme with plaintext modulus `t` and ciphertext modulus `q`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LweParams {
    pub q: u64,
    pub t: u64,
    pub n: usize,
}

impl LweParams {
    /// Scaling factor `delta = floor(q / t)` separating plaintext slots from noise.
    pub fn delta(&self) -> u64 {
        self.q / self.t
    }
}

/// An LWE ciphertext `(a, b)` satisfying `b ≈ <a, s> + delta * m + e (mod q)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LweCiphertext {
    pub a: Vec<u64>,
    pub b: u64,
}

fn mod_q(x: i128, q: u64) -> u64 {
    let q = q as i128;
    x.rem_euclid(q) as u64
}

fn dot_mod_q(a: &[u64], s: &[u64], q: u64) -> u64 {
    let q = q as u128;
    let mut acc = 0u128;
    for (&ai, &si) in a.iter().zip(s.iter()) {
        acc = (acc + (ai as u128 * si as u128) % q) % q;
    }
    acc as u64
}

/// Encrypts `msg` (reduced mod `t`) using secret key `sk`, mask `a`, and signed `noise`.
pub fn encrypt(
    params: &LweParams,
    sk: &[u64],
    msg: u64,
    a: Vec<u64>,
    noise: i64,
) -> LweCiphertext {
    assert_eq!(sk.len(), params.n);
    assert_eq!(a.len(), params.n);
    let a_mod: Vec<u64> = a.into_iter().map(|x| x % params.q).collect();
    let dot = dot_mod_q(&a_mod, sk, params.q) as i128;
    let m = (msg % params.t) as i128;
    let delta = params.delta() as i128;
    let b = mod_q(dot + delta * m + noise as i128, params.q);
    LweCiphertext { a: a_mod, b }
}

/// Decrypts an LWE ciphertext by removing `<a, s>` and rounding to the nearest plaintext slot.
pub fn decrypt(params: &LweParams, sk: &[u64], ct: &LweCiphertext) -> u64 {
    assert_eq!(sk.len(), params.n);
    assert_eq!(ct.a.len(), params.n);
    let dot = dot_mod_q(&ct.a, sk, params.q) as i128;
    let phase = mod_q(ct.b as i128 - dot, params.q) as u128;
    let q = params.q as u128;
    let t = params.t as u128;
    let rounded = (phase * t + q / 2) / q;
    (rounded % t) as u64
}

/// Returns the centered signed noise `e` in `(-q/2, q/2]` relative to `expected_msg`.
pub fn noise_estimate(params: &LweParams, sk: &[u64], ct: &LweCiphertext, expected_msg: u64) -> i64 {
    let dot = dot_mod_q(&ct.a, sk, params.q) as i128;
    let m = (expected_msg % params.t) as i128;
    let raw = mod_q(ct.b as i128 - dot - params.delta() as i128 * m, params.q) as i128;
    let q = params.q as i128;
    if raw > q / 2 {
        (raw - q) as i64
    } else {
        raw as i64
    }
}

/// Homomorphically adds two LWE ciphertexts component-wise modulo `q`.
pub fn add(params: &LweParams, c1: &LweCiphertext, c2: &LweCiphertext) -> LweCiphertext {
    assert_eq!(c1.a.len(), params.n);
    assert_eq!(c2.a.len(), params.n);
    let a = c1
        .a
        .iter()
        .zip(c2.a.iter())
        .map(|(&x, &y)| mod_q(x as i128 + y as i128, params.q))
        .collect();
    let b = mod_q(c1.b as i128 + c2.b as i128, params.q);
    LweCiphertext { a, b }
}

/// Homomorphically subtracts `c2` from `c1` component-wise modulo `q`.
pub fn sub(params: &LweParams, c1: &LweCiphertext, c2: &LweCiphertext) -> LweCiphertext {
    assert_eq!(c1.a.len(), params.n);
    assert_eq!(c2.a.len(), params.n);
    let a = c1
        .a
        .iter()
        .zip(c2.a.iter())
        .map(|(&x, &y)| mod_q(x as i128 - y as i128, params.q))
        .collect();
    let b = mod_q(c1.b as i128 - c2.b as i128, params.q);
    LweCiphertext { a, b }
}

/// Multiplies a ciphertext by a plaintext scalar `k` modulo `q`.
pub fn scale_plain(params: &LweParams, ct: &LweCiphertext, k: u64) -> LweCiphertext {
    assert_eq!(ct.a.len(), params.n);
    let q = params.q as u128;
    let ku = (k % params.q) as u128;
    let a = ct.a.iter().map(|&x| ((x as u128 * ku) % q) as u64).collect();
    let b = ((ct.b as u128 * ku) % q) as u64;
    LweCiphertext { a, b }
}
