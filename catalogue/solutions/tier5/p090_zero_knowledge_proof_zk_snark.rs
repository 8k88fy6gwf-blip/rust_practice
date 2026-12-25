//! Project 90: Zero-Knowledge Proof (zk-SNARK / STARK) System
//!
//! Pure-`std` finite-field arithmetic modulo the NTT-friendly prime `998_244_353`
//! (primitive root `3`), iterative Cooley-Tukey NTT, and fast polynomial multiplication.

/// NTT-friendly prime modulus: `119 * 2^23 + 1`.
pub const MOD: u64 = 998_244_353;
/// Primitive root modulo `MOD`.
pub const PRIMITIVE_ROOT: u64 = 3;

pub fn mod_add(a: u64, b: u64) -> u64 {
    let s = (a % MOD) + (b % MOD);
    if s >= MOD { s - MOD } else { s }
}

pub fn mod_sub(a: u64, b: u64) -> u64 {
    let a = a % MOD;
    let b = b % MOD;
    if a >= b { a - b } else { a + MOD - b }
}

pub fn mod_mul(a: u64, b: u64) -> u64 {
    ((u128::from(a % MOD) * u128::from(b % MOD)) % u128::from(MOD)) as u64
}

pub fn mod_pow(mut base: u64, mut exp: u64) -> u64 {
    base %= MOD;
    let mut res = 1u64;
    while exp > 0 {
        if (exp & 1) != 0 {
            res = mod_mul(res, base);
        }
        base = mod_mul(base, base);
        exp >>= 1;
    }
    res
}

pub fn mod_inv(a: u64) -> u64 {
    assert_ne!(a % MOD, 0, "cannot invert zero");
    mod_pow(a, MOD - 2)
}

/// In-place iterative Cooley-Tukey Number Theoretic Transform.
/// `buf.len()` must be a power of two.
pub fn ntt(buf: &mut [u64], invert: bool) {
    let n = buf.len();
    assert!(n.is_power_of_two(), "NTT length must be a power of two");

    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while (j & bit) != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            buf.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let wlen = if invert {
            mod_inv(mod_pow(PRIMITIVE_ROOT, (MOD - 1) / len as u64))
        } else {
            mod_pow(PRIMITIVE_ROOT, (MOD - 1) / len as u64)
        };
        let half = len / 2;
        for start in (0..n).step_by(len) {
            let mut w = 1u64;
            for k in 0..half {
                let u = buf[start + k];
                let v = mod_mul(buf[start + k + half], w);
                buf[start + k] = mod_add(u, v);
                buf[start + k + half] = mod_sub(u, v);
                w = mod_mul(w, wlen);
            }
        }
        len <<= 1;
    }

    if invert {
        let n_inv = mod_inv(n as u64);
        for x in buf.iter_mut() {
            *x = mod_mul(*x, n_inv);
        }
    }
}

/// Multiplies two polynomials over `GF(MOD)` using the NTT.
pub fn poly_mul_ntt(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let out_len = a.len() + b.len() - 1;
    let n = out_len.next_power_of_two();
    let mut fa = vec![0u64; n];
    let mut fb = vec![0u64; n];
    for (i, &x) in a.iter().enumerate() {
        fa[i] = x % MOD;
    }
    for (i, &x) in b.iter().enumerate() {
        fb[i] = x % MOD;
    }
    ntt(&mut fa, false);
    ntt(&mut fb, false);
    for i in 0..n {
        fa[i] = mod_mul(fa[i], fb[i]);
    }
    ntt(&mut fa, true);
    fa.truncate(out_len);
    fa
}
