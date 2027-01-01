fn naive_mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0i64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() { out[i + j] = (out[i + j] + x * y).rem_euclid(998244353); }
    }
    while out.len() > 1 && *out.last().unwrap() == 0 { out.pop(); }
    out
}

#[test]
fn ntt_convolution_matches_naive() {
    let a = vec![1, 2, 3, 4];
    let b = vec![5, -1, 2];
    assert_eq!(poly_mul(&a, &b), naive_mul(&a, &b));
    let c: Vec<i64> = (0..17).map(|i| (i * i * 7 - 3 * i + 1) as i64).collect();
    let d: Vec<i64> = (0..9).map(|i| (i * 5 + 2) as i64).collect();
    assert_eq!(poly_mul(&c, &d), naive_mul(&c, &d));
    let prod = poly_mul(&[1, 1], &[1, 1]);
    assert_eq!(prod, vec![1, 2, 1]);
    assert_eq!(poly_mul(&[1, 2, 3], &[1]), vec![1, 2, 3]);
}

#[test]
fn division_identity_and_evaluation() {
    let a = vec![2, 0, -3, 1, 4, 2];
    let b = vec![1, 1, -1];
    let (q, r) = poly_divmod(&a, &b);
    assert!(r.len() < b.len());
    let rec = poly_mul(&q, &b);
    // Add remainder and compare modulo MOD.
    let maxlen = rec.len().max(r.len()).max(a.len());
    for i in 0..maxlen {
        let lhs = *a.get(i).unwrap_or(&0);
        let rhs = (*rec.get(i).unwrap_or(&0) + *r.get(i).unwrap_or(&0)).rem_euclid(998244353);
        assert_eq!(lhs.rem_euclid(998244353), rhs, "coeff {i}");
    }
    assert_eq!(poly_eval(&a, 3), a.iter().rev().fold(0i64, |acc, &c| (acc * 3 + c).rem_euclid(998244353)));
}

#[test]
fn series_inverse_and_trimming() {
    let a = vec![1, 2, 3];
    let inv = poly_inv_series(&a, 8);
    let prod = poly_mul(&a, &inv);
    assert_eq!(prod[0], 1);
    for i in 1..8 { assert_eq!(prod[i], 0, "coefficient {i}"); }
    let mut t = vec![1, 2, 0, 0];
    poly_trim(&mut t);
    assert_eq!(t, vec![1, 2]);
    let mut zero = vec![0, 0, 0];
    poly_trim(&mut zero);
    assert_eq!(zero, vec![0]);
}
