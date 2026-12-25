//! Project 103: Post-Quantum Cryptographic Suite & Hybrid Protocol Stack
//!
//! Pure-`std` ML-KEM (`q = 3329`, `n = 256`) Number-Theoretic Transform (NTT),
//! inverse NTT, base multiplication in `Z_q[X]/(X^256 + 1)`, and constant-time
//! byte comparison.

pub const MLKEM_Q: i32 = 3329;
pub const MLKEM_N: usize = 256;
pub const MLKEM_ZETA: i32 = 17;

/// Reduces `x` into the canonical interval `[0, MLKEM_Q)`.
pub fn mod_q(x: i32) -> i32 {
    x.rem_euclid(MLKEM_Q)
}

/// Computes `base^exp mod m` using binary exponentiation.
pub fn mod_pow(mut base: i64, mut exp: u64, m: i64) -> i64 {
    let mut res = 1i64;
    base = base.rem_euclid(m);
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * base) % m;
        }
        base = (base * base) % m;
        exp >>= 1;
    }
    res
}

fn bitrev7(mut x: usize) -> u64 {
    let mut r = 0u64;
    for _ in 0..7 {
        r = (r << 1) | (x as u64 & 1);
        x >>= 1;
    }
    r
}

fn zetas() -> [i32; 128] {
    let mut table = [0i32; 128];
    for (i, slot) in table.iter_mut().enumerate() {
        *slot = mod_pow(MLKEM_ZETA as i64, bitrev7(i), MLKEM_Q as i64) as i32;
    }
    table
}

/// Constant-time slice equality using XOR accumulation (no secret-dependent early return).
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Forward Cooley-Tukey NTT over `Z_3329[X]/(X^256 + 1)` producing 128 degree-1 pairs.
pub fn ntt(poly: &mut [i32; MLKEM_N]) {
    let z = zetas();
    for x in poly.iter_mut() {
        *x = mod_q(*x);
    }
    let mut k = 1usize;
    let mut len = 128usize;
    while len >= 2 {
        let mut start = 0usize;
        while start < MLKEM_N {
            let zeta = z[k];
            k += 1;
            for j in start..(start + len) {
                let t = mod_q(zeta * poly[j + len]);
                poly[j + len] = mod_q(poly[j] - t);
                poly[j] = mod_q(poly[j] + t);
            }
            start += 2 * len;
        }
        len >>= 1;
    }
}

/// Inverse Gentleman-Sande NTT scaled by `128^-1 mod 3329`.
pub fn inv_ntt(poly: &mut [i32; MLKEM_N]) {
    let z = zetas();
    for x in poly.iter_mut() {
        *x = mod_q(*x);
    }
    let mut k = 127usize;
    let mut len = 2usize;
    while len <= 128 {
        let mut start = 0usize;
        while start < MLKEM_N {
            let zeta = z[k];
            k = k.saturating_sub(1);
            for j in start..(start + len) {
                let t = poly[j];
                poly[j] = mod_q(t + poly[j + len]);
                poly[j + len] = mod_q(zeta * (poly[j + len] - t));
            }
            start += 2 * len;
        }
        len <<= 1;
    }
    // 128^-1 mod 3329 = 3303
    let inv_n = 3303i32;
    for x in poly.iter_mut() {
        *x = mod_q(*x * inv_n);
    }
}

fn base_mul_pair(a0: i32, a1: i32, b0: i32, b1: i32, gamma: i32) -> (i32, i32) {
    let c0 = mod_q(a0 * b0 + mod_q(a1 * b1) * gamma);
    let c1 = mod_q(a0 * b1 + a1 * b0);
    (c0, c1)
}

/// Pointwise multiplication of two NTT-domain polynomials (128 quadratic pairs mod `X^2 - zeta_i`).
pub fn base_mul_ntt(a: &[i32; MLKEM_N], b: &[i32; MLKEM_N]) -> [i32; MLKEM_N] {
    let z = zetas();
    let mut out = [0i32; MLKEM_N];
    for i in 0..64 {
        let gamma = z[64 + i];
        let idx = 4 * i;
        let (c0, c1) = base_mul_pair(a[idx], a[idx + 1], b[idx], b[idx + 1], gamma);
        out[idx] = c0;
        out[idx + 1] = c1;
        let (c2, c3) = base_mul_pair(a[idx + 2], a[idx + 3], b[idx + 2], b[idx + 3], mod_q(-gamma));
        out[idx + 2] = c2;
        out[idx + 3] = c3;
    }
    out
}

/// Multiplies two polynomials in `Z_3329[X]/(X^256 + 1)` via NTT.
pub fn poly_mul_ntt(a: &[i32; MLKEM_N], b: &[i32; MLKEM_N]) -> [i32; MLKEM_N] {
    let mut fa = *a;
    let mut fb = *b;
    ntt(&mut fa);
    ntt(&mut fb);
    let mut prod = base_mul_ntt(&fa, &fb);
    inv_ntt(&mut prod);
    prod
}

/// Reference schoolbook multiplication in `Z_3329[X]/(X^256 + 1)`.
pub fn poly_mul_schoolbook(a: &[i32; MLKEM_N], b: &[i32; MLKEM_N]) -> [i32; MLKEM_N] {
    let mut out = [0i32; MLKEM_N];
    for i in 0..MLKEM_N {
        for j in 0..MLKEM_N {
            let term = mod_q(mod_q(a[i]) * mod_q(b[j]));
            if i + j < MLKEM_N {
                out[i + j] = mod_q(out[i + j] + term);
            } else {
                out[i + j - MLKEM_N] = mod_q(out[i + j - MLKEM_N] - term);
            }
        }
    }
    out
}
