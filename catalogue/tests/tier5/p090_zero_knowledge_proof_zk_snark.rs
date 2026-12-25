#[test]
fn field_arithmetic_and_inverse() {
    assert_eq!(mod_add(MOD - 3, 5), 2);
    assert_eq!(mod_sub(2, 5), MOD - 3);
    let x = 123_456_789;
    assert_eq!(mod_mul(x, mod_inv(x)), 1);
}

#[test]
fn ntt_round_trips_original_vector() {
    let orig = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let mut buf = orig.clone();
    ntt(&mut buf, false);
    assert_ne!(buf, orig);
    ntt(&mut buf, true);
    assert_eq!(buf, orig);
}

#[test]
fn poly_mul_ntt_matches_schoolbook() {
    // (1 + 2x + 3x^2)(4 + 5x) = 4 + 13x + 22x^2 + 15x^3
    let a = [1, 2, 3];
    let b = [4, 5];
    assert_eq!(poly_mul_ntt(&a, &b), vec![4, 13, 22, 15]);
}
