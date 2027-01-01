//! Pedagogical Pedersen commitments and Schnorr identification/signatures
//! over a small prime-order subgroup (toy parameters — not production crypto).

const P: u64 = 23;
const Q: u64 = 11;
const G: u64 = 2;
const H: u64 = 4; // another subgroup generator (4 = 2^2 mod 23 has order 11)

fn mul_mod(a: u64, b: u64, m: u64) -> u64 { ((a as u128 * b as u128) % m as u128) as u64 }
fn pow_mod(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 { result = mul_mod(result, base, modulus); }
        base = mul_mod(base, base, modulus);
        exp >>= 1;
    }
    result
}

fn hash_mod_q(parts: &[&[u8]]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for part in parts {
        for &b in *part {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        h ^= 0xff;
        h = h.wrapping_mul(0x100000001b3);
    }
    (h % Q) + 1
}

pub fn pedersen_commit(message: u64, blinding: u64) -> u64 {
    let gm = pow_mod(G, message % Q, P);
    let hb = pow_mod(H, blinding % Q, P);
    mul_mod(gm, hb, P)
}

pub fn pedersen_verify(commitment: u64, message: u64, blinding: u64) -> bool {
    commitment == pedersen_commit(message, blinding)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PublicKey { pub p: u64, pub q: u64, pub g: u64, pub y: u64 }

pub fn schnorr_keypair(secret: u64) -> (u64, PublicKey) {
    let x = secret % (Q - 1) + 1;
    let y = pow_mod(G, x, P);
    (x, PublicKey { p: P, q: Q, g: G, y })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SchnorrSignature { pub e: u64, pub s: u64 }

pub fn schnorr_sign(message: &[u8], secret: u64, pk: &PublicKey) -> SchnorrSignature {
    let mut k = hash_mod_q(&[&secret.to_le_bytes(), message, b"nonce"]);
    if k == 0 { k = 1; }
    let r = pow_mod(pk.g, k, pk.p);
    let e = hash_mod_q(&[&r.to_le_bytes(), message]);
    let s = ((k as u128 + (e as u128) * (secret as u128)) % pk.q as u128) as u64;
    SchnorrSignature { e, s }
}

pub fn schnorr_verify(message: &[u8], pk: &PublicKey, sig: &SchnorrSignature) -> bool {
    if sig.s >= pk.q || sig.e == 0 || sig.e >= pk.q { return false; }
    let gs = pow_mod(pk.g, sig.s, pk.p);
    let inv_e = if sig.e == 0 { 0 } else { pk.q - (sig.e % pk.q) };
    let y_inv_e = pow_mod(pk.y, inv_e, pk.p);
    let r_prime = mul_mod(gs, y_inv_e, pk.p);
    let e_prime = hash_mod_q(&[&r_prime.to_le_bytes(), message]);
    e_prime == sig.e
}

pub fn verify_commitment_opening(commitment: u64, message: u64, blinding: u64) -> bool {
    pedersen_verify(commitment, message, blinding)
}
