//! ALG-11: Miller-Rabin Deterministic 64-Bit Primality & Modular Arithmetic — Reference Solution.

/// Deterministic witness bases sufficient for all `n < 2^64`.
const BASES: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

pub fn mod_mul(a: u64, b: u64, modulus: u64) -> u64 {
    assert!(modulus > 0, "modulus must be positive");
    (((a as u128) * (b as u128)) % (modulus as u128)) as u64
}

pub fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    assert!(modulus > 0, "modulus must be positive");
    if modulus == 1 {
        return 0;
    }
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 {
            result = mod_mul(result, base, modulus);
        }
        exp >>= 1;
        if exp > 0 {
            base = mod_mul(base, base, modulus);
        }
    }
    result
}

pub fn mod_inv(a: u64, modulus: u64) -> Option<u64> {
    if modulus <= 1 {
        return None;
    }
    let m = modulus as i128;
    let (mut old_r, mut r) = (a as i128 % m, m);
    let (mut old_s, mut s) = (1i128, 0i128);

    while r != 0 {
        let q = old_r / r;
        (old_r, r) = (r, old_r - q * r);
        (old_s, s) = (s, old_s - q * s);
    }

    if old_r != 1 {
        return None;
    }
    Some(old_s.rem_euclid(m) as u64)
}

pub fn is_prime_u64(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    for &p in &BASES {
        if n == p {
            return true;
        }
        if n % p == 0 {
            return false;
        }
    }

    // Write n - 1 = d * 2^s with d odd.
    let mut d = n - 1;
    let s = d.trailing_zeros();
    d >>= s;

    'witness: for &a in &BASES {
        let a = a % n;
        if a == 0 {
            continue;
        }
        let mut x = mod_pow(a, d, n);
        if x == 1 || x == n - 1 {
            continue;
        }
        for _ in 1..s {
            x = mod_mul(x, x, n);
            if x == n - 1 {
                continue 'witness;
            }
        }
        return false;
    }
    true
}
