//! LC-05: Bit Manipulation & Number Theory Primitives.

pub fn single_number_xor(nums: &[i64]) -> i64 {
    nums.iter().copied().fold(0i64, |acc, x| acc ^ x)
}

pub fn sieve_of_eratosthenes(limit: usize) -> Vec<usize> {
    if limit < 2 {
        return Vec::new();
    }
    let mut is_prime = vec![true; limit + 1];
    is_prime[0] = false;
    is_prime[1] = false;
    let mut p = 2usize;
    while p * p <= limit {
        if is_prime[p] {
            let mut m = p * p;
            while m <= limit {
                is_prime[m] = false;
                m += p;
            }
        }
        p += 1;
    }
    is_prime
        .into_iter()
        .enumerate()
        .filter_map(|(i, prime)| prime.then_some(i))
        .collect()
}

pub fn mod_pow(base: u64, mut exp: u64, modulus: u64) -> u64 {
    assert!(modulus > 0, "modulus must be positive");
    if modulus == 1 {
        return 0;
    }
    let m = modulus as u128;
    let mut b = (base as u128) % m;
    let mut result = 1u128;
    while exp > 0 {
        if exp & 1 == 1 {
            result = (result * b) % m;
        }
        b = (b * b) % m;
        exp >>= 1;
    }
    result as u64
}

pub fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

pub fn count_set_bits_range(n: u32) -> Vec<u32> {
    let len = n as usize + 1;
    let mut dp = vec![0u32; len];
    for i in 1..len {
        dp[i] = dp[i >> 1] + (i & 1) as u32;
    }
    dp
}
