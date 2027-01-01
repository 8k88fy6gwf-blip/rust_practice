//! Deterministic 64-bit Miller-Rabin primality, Pollard-Brent rho, Pollard
//! p-1 and complete integer factorization.

fn mul_mod(a: u64, b: u64, m: u64) -> u64 { ((a as u128 * b as u128) % m as u128) as u64 }
fn pow_mod(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64 % modulus;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 { result = mul_mod(result, base, modulus); }
        base = mul_mod(base, base, modulus);
        exp >>= 1;
    }
    result
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    for &p in &[2u64, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37] {
        if n == p { return true; }
        if n % p == 0 { return false; }
    }
    let mut d = n - 1;
    let mut s = 0u32;
    while d & 1 == 0 { d >>= 1; s += 1; }
    let bases = [2u64, 325, 9375, 28178, 450775, 9780504, 1795265022];
    for &a in &bases {
        if a % n == 0 { continue; }
        let mut x = pow_mod(a % n, d, n);
        if x == 1 || x == n - 1 { continue; }
        let mut composite = true;
        for _ in 0..s.saturating_sub(1) {
            x = mul_mod(x, x, n);
            if x == n - 1 { composite = false; break; }
        }
        if composite { return false; }
    }
    true
}

fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 { let t = a % b; a = b; b = t; }
    a
}

pub fn pollard_rho(n: u64) -> Option<u64> {
    if n % 2 == 0 { return if n == 2 { None } else { Some(2) }; }
    if is_prime(n) { return None; }
    for c in 1u64..64 {
        let mut y = (c + 1) % n;
        let c1 = c + 2;
        let mut m = 128u64;
        let mut g = 1u64;
        let mut r = 1u64;
        let mut q = 1u64;
        let mut x = 0u64;
        let mut ys = 0u64;
        while g == 1 {
            x = y;
            for _ in 0..r { y = (mul_mod(y, y, n) + c1) % n; }
            let mut k = 0u64;
            while k < r && g == 1 {
                ys = y;
                let lim = m.min(r - k);
                for _ in 0..lim {
                    y = (mul_mod(y, y, n) + c1) % n;
                    q = mul_mod(q, x.abs_diff(y), n);
                }
                g = gcd(q, n);
                k += lim;
            }
            r <<= 1;
        }
        if g == n {
            loop {
                ys = (mul_mod(ys, ys, n) + c1) % n;
                g = gcd(x.abs_diff(ys), n);
                if g > 1 { break; }
            }
        }
        if g > 1 && g < n { return Some(g); }
    }
    let mut d = 3u64;
    while d * d <= n {
        if n % d == 0 { return Some(d); }
        d += 2;
    }
    None
}

pub fn pollard_p_minus_one(n: u64, bound: u64) -> Option<u64> {
    if n % 2 == 0 { return if n == 2 { None } else { Some(2) }; }
    let mut a = 2u64;
    for j in 2..=bound {
        a = pow_mod(a, j, n);
        if j % 8 == 0 || j == bound {
            let g = gcd(a + n - 1, n);
            if g > 1 && g < n { return Some(g); }
            if g == n { return None; }
        }
    }
    None
}

pub fn factorize(n: u64) -> Vec<u64> {
    assert!(n > 0);
    if n == 1 { return Vec::new(); }
    let mut out = Vec::new();
    fn rec(n: u64, out: &mut Vec<u64>) {
        if n == 1 { return; }
        if is_prime(n) { out.push(n); return; }
        if n % 2 == 0 { out.push(2); rec(n / 2, out); return; }
        let d = pollard_rho(n)
            .or_else(|| pollard_p_minus_one(n, 2000))
            .unwrap_or_else(|| {
                let mut p = 3u64;
                while p * p <= n && n % p != 0 { p += 2; }
                if p * p > n { n } else { p }
            });
        rec(d, out);
        rec(n / d, out);
    }
    rec(n, &mut out);
    out.sort_unstable();
    out
}
