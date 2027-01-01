//! Number theory lab: GCD, modular exponentiation, primality and trial factorization.

pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 { let t = a % b; a = b; b = t; }
    a
}

pub fn mod_pow(mut base: u64, mut exp: u64, modulus: u64) -> u64 {
    let mut result = 1u64 % modulus;
    base %= modulus;
    while exp > 0 {
        if exp & 1 == 1 { result = ((result as u128 * base as u128) % modulus as u128) as u64; }
        base = ((base as u128 * base as u128) % modulus as u128) as u64;
        exp >>= 1;
    }
    result
}

pub fn is_prime(n: u64) -> bool {
    if n < 2 { return false; }
    if n % 2 == 0 { return n == 2; }
    let mut d = 3;
    while d * d <= n {
        if n % d == 0 { return false; }
        d += 2;
    }
    true
}

pub fn factorize(mut n: u64) -> Vec<u64> {
    let mut out = Vec::new();
    let mut d = 2u64;
    while d * d <= n {
        while n % d == 0 { out.push(d); n /= d; }
        d = if d == 2 { 3 } else { d + 2 };
    }
    if n > 1 { out.push(n); }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gcd_and_mod_pow() {
        assert_eq!(gcd(48, 18), 6);
        assert_eq!(mod_pow(2, 10, 1000), 24);
        assert_eq!(mod_pow(3, 200, 50), 1);
    }

    #[test]
    fn primality_and_factorization() {
        assert!(is_prime(97) && is_prime(1_000_000_007));
        assert!(!is_prime(561) && !is_prime(1));
        let f = factorize(360);
        assert_eq!(f, vec![2, 2, 2, 3, 3, 5]);
        assert_eq!(f.iter().product::<u64>(), 360);
    }
}
