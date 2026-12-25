#[test]
fn zeta_is_primitive_256th_root_of_unity() {
    assert_eq!(mod_pow(MLKEM_ZETA as i64, 128, MLKEM_Q as i64), MLKEM_Q as i64 - 1);
    assert_eq!(mod_pow(MLKEM_ZETA as i64, 256, MLKEM_Q as i64), 1);
    assert_eq!((128 * 3303) % MLKEM_Q, 1);
}

#[test]
fn ntt_round_trip_identity() {
    let mut orig = [0i32; MLKEM_N];
    for (i, slot) in orig.iter_mut().enumerate() {
        *slot = ((i * 73 + 19) % MLKEM_Q as usize) as i32;
    }
    let mut poly = orig;
    ntt(&mut poly);
    assert_ne!(poly, orig);
    inv_ntt(&mut poly);
    assert_eq!(poly, orig);
}

#[test]
fn ntt_poly_mul_matches_schoolbook() {
    let mut a = [0i32; MLKEM_N];
    let mut b = [0i32; MLKEM_N];
    for i in 0..MLKEM_N {
        a[i] = ((i * 13 + 5) % MLKEM_Q as usize) as i32;
        b[i] = ((i * 29 + 11) % MLKEM_Q as usize) as i32;
    }
    assert_eq!(poly_mul_ntt(&a, &b), poly_mul_schoolbook(&a, &b));
}

#[test]
fn ct_eq_compares_bytes_accurately() {
    assert!(ct_eq(b"mlkem-768", b"mlkem-768"));
    assert!(!ct_eq(b"mlkem-768", b"mlkem-769"));
    assert!(!ct_eq(b"short", b"longer"));
}
