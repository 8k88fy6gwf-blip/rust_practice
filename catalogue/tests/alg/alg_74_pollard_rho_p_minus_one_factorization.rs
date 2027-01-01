#[test]
fn miller_rabin_detects_primes_and_composites() {
    for p in [2u64, 3, 5, 17, 97, 1009, 1_000_000_007, 1_000_000_009, 18_446_744_073_709_551_557] {
        assert!(is_prime(p), "{p} should be prime");
    }
    for c in [0u64, 1, 4, 9, 15, 21, 561, 341, 1729, 1_000_000_007 * 1_000_000_009] {
        assert!(!is_prime(c), "{c} should be composite");
    }
}

#[test]
fn pollard_algorithms_find_nontrivial_factors() {
    let n = 1_000_000_007u64 * 1_000_000_009u64;
    let d = pollard_rho(n).unwrap();
    assert!(d > 1 && d < n && n % d == 0);
    assert!(d == 1_000_000_007 || d == 1_000_000_009);
    let smooth = 1009u64 * 1013;
    let f = pollard_p_minus_one(smooth, 2000).or_else(|| pollard_rho(smooth));
    let f = f.unwrap();
    assert!(f > 1 && f < smooth && smooth % f == 0);
}

#[test]
fn factorize_products_powers_and_primes() {
    let cases: [(u64, Vec<u64>); 6] = [
        (1, vec![]),
        (97, vec![97]),
        (1024, vec![2; 10]),
        (360, vec![2, 2, 2, 3, 3, 5]),
        (1009 * 1013, vec![1009, 1013]),
        (999_983 * 999_979, vec![999_979, 999_983]),
    ];
    for (n, expected) in cases {
        let got = factorize(n);
        assert_eq!(got, expected, "n={n}");
        assert_eq!(got.iter().product::<u64>(), n);
        assert!(got.iter().all(|&p| is_prime(p)));
    }
}
