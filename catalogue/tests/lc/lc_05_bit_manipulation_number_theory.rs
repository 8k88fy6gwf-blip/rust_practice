#[test]
fn single_number_xor_cases() {
    assert_eq!(single_number_xor(&[4, 1, 2, 1, 2]), 4);
    assert_eq!(single_number_xor(&[-7, 3, -7, 9, 9]), 3);
    assert_eq!(single_number_xor(&[42]), 42);
}

#[test]
fn sieve_cases() {
    assert_eq!(sieve_of_eratosthenes(0), Vec::<usize>::new());
    assert_eq!(sieve_of_eratosthenes(1), Vec::<usize>::new());
    assert_eq!(sieve_of_eratosthenes(30), vec![2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
    assert_eq!(sieve_of_eratosthenes(1000).len(), 168);
}

#[test]
fn mod_pow_and_gcd_cases() {
    assert_eq!(mod_pow(2, 10, 1000), 24);
    assert_eq!(mod_pow(12345, 0, 1), 0);
    // Fermat's little theorem for prime modulus 1_000_000_007.
    let p = 1_000_000_007u64;
    assert_eq!(mod_pow(987_654_321, p - 1, p), 1);
    assert_eq!(mod_pow(u64::MAX, 2, u64::MAX - 58), 58 * 58);
    assert_eq!(gcd(48, 18), 6);
    assert_eq!(gcd(0, 13), 13);
}

#[test]
fn count_set_bits_range_cases() {
    assert_eq!(count_set_bits_range(5), vec![0, 1, 1, 2, 1, 2]);
    let bits = count_set_bits_range(255);
    for (i, &c) in bits.iter().enumerate() {
        assert_eq!(c, i.count_ones());
    }
}
