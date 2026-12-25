#[test]
fn small_primes_and_composites() {
    let primes = [2u64, 3, 5, 7, 11, 13, 97, 997, 65537];
    for p in primes {
        assert!(is_prime_u64(p), "{p} should be prime");
    }
    let composites = [0u64, 1, 4, 6, 9, 15, 25, 49, 100, 999];
    for c in composites {
        assert!(!is_prime_u64(c), "{c} should be composite");
    }
}

#[test]
fn carmichael_numbers_are_rejected() {
    for c in [561u64, 1105, 1729, 2465, 2821, 6601, 8911, 41041, 341_550_071_728_321] {
        assert!(!is_prime_u64(c), "Carmichael/strong-pseudoprime {c} must be composite");
    }
}

#[test]
fn large_64bit_primes_and_neighbors() {
    let m61 = (1u64 << 61) - 1;
    assert!(is_prime_u64(m61));
    assert!(!is_prime_u64(m61 - 2));

    let max_prime = u64::MAX - 58; // 18446744073709551557
    assert!(is_prime_u64(max_prime));
    assert!(!is_prime_u64(u64::MAX));
    assert!(!is_prime_u64(max_prime - 2));
}

#[test]
fn mod_pow_and_mod_inv_round_trip() {
    let p = 1_000_000_007u64;
    // Fermat's little theorem: a^(p-1) == 1 mod p
    assert_eq!(mod_pow(123_456_789, p - 1, p), 1);

    let inv = mod_inv(42, p).unwrap();
    assert_eq!(mod_mul(42, inv, p), 1);
    assert_eq!(mod_inv(6, 9), None);

    // Textbook small RSA encrypt/decrypt cycle (p=61, q=53, n=3233, e=17, d=2753).
    let (n, e, d) = (3233u64, 17u64, 2753u64);
    let msg = 65u64;
    let cipher = mod_pow(msg, e, n);
    assert_eq!(mod_pow(cipher, d, n), msg);
}
