//! Number-Theoretic Transform modulo 998244353 with polynomial multiplication,
//! evaluation, division/remainder and formal power-series inverse.

pub const MOD: i64 = 998244353;
pub const PRIMITIVE_ROOT: i64 = 3;

fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 { result = result * base % modulus; }
        base = base * base % modulus;
        exp >>= 1;
    }
    result
}

fn norm_mod(x: i64) -> u64 {
    let m = MOD as i64;
    let r = ((x % m) + m) % m;
    r as u64
}

pub fn ntt(a: &mut [u64], invert: bool) {
    let n = a.len();
    assert!(n.is_power_of_two());
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 { j ^= bit; bit >>= 1; }
        j ^= bit;
        if i < j { a.swap(i, j); }
    }
    let mut len = 2usize;
    while len <= n {
        let mut wlen = mod_pow(PRIMITIVE_ROOT as u64, ((MOD - 1) as u64) / len as u64, MOD as u64);
        if invert { wlen = mod_pow(wlen, MOD as u64 - 2, MOD as u64); }
        for start in (0..n).step_by(len) {
            let mut w = 1u64;
            for k in 0..len / 2 {
                let u = a[start + k];
                let v = a[start + k + len / 2] * w % MOD as u64;
                a[start + k] = (u + v) % MOD as u64;
                a[start + k + len / 2] = (u + MOD as u64 - v) % MOD as u64;
                w = w * wlen % MOD as u64;
            }
        }
        len <<= 1;
    }
    if invert {
        let inv_n = mod_pow(n as u64, MOD as u64 - 2, MOD as u64);
        for x in a.iter_mut() { *x = *x * inv_n % MOD as u64; }
    }
}

pub fn poly_trim(a: &mut Vec<i64>) {
    while a.len() > 1 && a.last() == Some(&0) { a.pop(); }
    if a.is_empty() { a.push(0); }
}

pub fn poly_mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    if a.is_empty() || b.is_empty() { return vec![0]; }
    let need = a.len() + b.len() - 1;
    let n = need.next_power_of_two();
    let mut fa: Vec<u64> = a.iter().map(|&x| norm_mod(x)).collect();
    let mut fb: Vec<u64> = b.iter().map(|&x| norm_mod(x)).collect();
    fa.resize(n, 0); fb.resize(n, 0);
    ntt(&mut fa, false); ntt(&mut fb, false);
    for i in 0..n { fa[i] = fa[i] * fb[i] % MOD as u64; }
    ntt(&mut fa, true);
    let mut out: Vec<i64> = fa[..need].iter().map(|&x| x as i64).collect();
    poly_trim(&mut out);
    out
}

pub fn poly_eval(a: &[i64], x: i64) -> i64 {
    let xm = norm_mod(x);
    let mut acc = 0u64;
    for &c in a.iter().rev() { acc = (acc * xm + norm_mod(c)) % MOD as u64; }
    acc as i64
}

pub fn poly_divmod(a: &[i64], b: &[i64]) -> (Vec<i64>, Vec<i64>) {
    let mut rem: Vec<i64> = a.iter().map(|&x| norm_mod(x) as i64).collect();
    poly_trim(&mut rem);
    let mut div = b.iter().map(|&x| norm_mod(x) as i64).collect::<Vec<i64>>();
    poly_trim(&mut div);
    assert_ne!(div.last(), Some(&0), "division by zero polynomial");
    if rem.len() < div.len() { return (vec![0], rem); }
    let db = div.len() - 1;
    let inv_lead = mod_pow(*div.last().unwrap() as u64, MOD as u64 - 2, MOD as u64) as i64;
    let mut q = vec![0i64; rem.len() - div.len() + 1];
    while rem.len() >= div.len() && rem.iter().any(|&x| x != 0) {
        let shift = rem.len() - div.len();
        let coef = (rem.last().copied().unwrap() * inv_lead) % MOD;
        let coef_pos = ((coef % MOD) + MOD) % MOD;
        q[shift] = (q[shift] + coef_pos) % MOD;
        for i in 0..div.len() {
            let idx = i + shift;
            rem[idx] = ((rem[idx] - coef_pos * div[i]) % MOD + MOD) % MOD;
        }
        poly_trim(&mut rem);
        if rem.len() < div.len() { break; }
    }
    poly_trim(&mut q);
    poly_trim(&mut rem);
    (q, rem)
}

pub fn poly_inv_series(a: &[i64], n: usize) -> Vec<i64> {
    assert!(n > 0 && !a.is_empty());
    let a0_inv = mod_pow(norm_mod(a[0]), MOD as u64 - 2, MOD as u64) as i64;
    let mut res = vec![a0_inv];
    let mut len = 1usize;
    while len < n {
        len = (len * 2).min(n);
        let mut prod = poly_mul(a, &res);
        prod.resize(len, 0);
        for x in prod.iter_mut() { *x = ((-*x) % MOD + MOD) % MOD; }
        prod[0] = (prod[0] + 2) % MOD;
        let mut next = poly_mul(&res, &prod);
        next.resize(len, 0);
        res = next;
    }
    res.truncate(n);
    res
}

pub fn poly_mod_convert(a: &[i64]) -> Vec<i64> {
    let mut out: Vec<i64> = a.iter().map(|&x| norm_mod(x) as i64).collect();
    poly_trim(&mut out);
    out
}
