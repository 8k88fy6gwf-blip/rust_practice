#[test]
fn ntt_round_trip() {
    let orig = vec![3, 1, 4, 1, 5, 9, 2, 6];
    let mut buf = orig.clone();
    ntt(&mut buf, false);
    ntt(&mut buf, true);
    assert_eq!(buf, orig);
}

#[test]
fn convolve_matches_naive_small_and_large_coeffs() {
    let a = vec![1, 2, 3, 4];
    let b = vec![5, 6, 7];
    assert_eq!(convolve_mod(&a, &b), vec![5, 16, 34, 52, 45, 28]);

    let x = vec![998_244_352, 123_456_789, 555_555_555, 7, 42, 99];
    let y = vec![888_888_888, 1, 998_244_350, 314_159_265, 271_828_182];
    let mut expected = vec![0u64; x.len() + y.len() - 1];
    for (i, &xi) in x.iter().enumerate() {
        for (j, &yj) in y.iter().enumerate() {
            let add = (xi as u128 * yj as u128) % NTT_MOD as u128;
            expected[i + j] = (expected[i + j] + add as u64) % NTT_MOD;
        }
    }
    assert_eq!(convolve_mod(&x, &y), expected);
}

#[test]
fn convolve_empty() {
    assert_eq!(convolve_mod(&[], &[1, 2, 3]), Vec::<u64>::new());
    assert_eq!(convolve_mod(&[1], &[]), Vec::<u64>::new());
}
