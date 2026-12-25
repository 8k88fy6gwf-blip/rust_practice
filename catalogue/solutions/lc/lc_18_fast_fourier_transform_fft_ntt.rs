//! LC-18: Number Theoretic Transform (NTT) & Polynomial Convolution.

pub const NTT_MOD: u64 = 998_244_353;
pub const PRIMITIVE_ROOT: u64 = 3;

pub fn mod_pow(base: u64, mut exp: u64) -> u64 {
    let m = NTT_MOD as u128;
    let mut b = (base % NTT_MOD) as u128;
    let mut res = 1u128;
    while exp > 0 {
        if exp & 1 == 1 {
            res = (res * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    res as u64
}

pub fn ntt(a: &mut [u64], invert: bool) {
    let n = a.len();
    assert!(n.is_power_of_two(), "NTT length must be a power of two");
    let m = NTT_MOD as u128;

    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            a.swap(i, j);
        }
    }

    let mut len = 2usize;
    while len <= n {
        let wlen = if invert {
            mod_pow(PRIMITIVE_ROOT, NTT_MOD - 1 - (NTT_MOD - 1) / len as u64)
        } else {
            mod_pow(PRIMITIVE_ROOT, (NTT_MOD - 1) / len as u64)
        } as u128;
        let half = len / 2;
        for start in (0..n).step_by(len) {
            let mut w = 1u128;
            for k in 0..half {
                let u = a[start + k] as u128;
                let v = (a[start + k + half] as u128 * w) % m;
                let add = u + v;
                a[start + k] = (if add >= m { add - m } else { add }) as u64;
                let sub = if u >= v { u - v } else { u + m - v };
                a[start + k + half] = sub as u64;
                w = (w * wlen) % m;
            }
        }
        len <<= 1;
    }

    if invert {
        let n_inv = mod_pow(n as u64, NTT_MOD - 2) as u128;
        for x in a.iter_mut() {
            *x = ((*x as u128 * n_inv) % m) as u64;
        }
    }
}

pub fn convolve_mod(a: &[u64], b: &[u64]) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let out_len = a.len() + b.len() - 1;
    let n = out_len.next_power_of_two();
    let mut fa = vec![0u64; n];
    let mut fb = vec![0u64; n];
    for (i, &x) in a.iter().enumerate() {
        fa[i] = x % NTT_MOD;
    }
    for (i, &x) in b.iter().enumerate() {
        fb[i] = x % NTT_MOD;
    }
    ntt(&mut fa, false);
    ntt(&mut fb, false);
    let m = NTT_MOD as u128;
    for i in 0..n {
        fa[i] = ((fa[i] as u128 * fb[i] as u128) % m) as u64;
    }
    ntt(&mut fa, true);
    fa.truncate(out_len);
    fa
}
