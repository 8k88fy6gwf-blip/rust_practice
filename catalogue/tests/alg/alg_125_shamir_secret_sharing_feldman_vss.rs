#[test]
fn threshold_shares_reconstruct_secret() {
    let secret = 123_456_789u64;
    let shares = split_secret(secret, 3, 5, 42);
    assert_eq!(shares.len(), 5);
    assert_eq!(combine_shares(&shares[0..3]), Some(secret));
    assert_eq!(combine_shares(&[shares[1], shares[3], shares[4]]), Some(secret));
    assert_ne!(shares[0].y, secret);
    assert!(combine_shares(&[shares[0], shares[0]]).is_none());
    assert!(combine_shares(&[]).is_none());
}

#[test]
fn feldman_commitments_verify_and_detect_tampering() {
    let coeffs = [7u64, 11, 13];
    let shares = split_with_coefficients(7, &coeffs, 4);
    let commits = feldman_commit(&coeffs, 5);
    for s in &shares { assert!(verify_share(s, &commits, 5)); }
    let mut bad = shares[1];
    bad.y = (bad.y + 1) % 2_305_843_009_213_693_951;
    assert!(!verify_share(&bad, &commits, 5));
    assert_eq!(combine_shares(&shares[0..3]), Some(7));
}

#[test]
fn field_arithmetic_and_single_share() {
    assert_eq!(add_mod(P - 1, 2), 1);
    assert_eq!(mul_mod(P - 1, P - 1), 1);
    assert_eq!(mul_mod(123, inv_mod(123)), 1);
    let one = split_secret(99, 1, 3, 1);
    assert_eq!(combine_shares(&[one[2]]), Some(99));
    assert_eq!(evaluate_polynomial(&[1, 2, 3], 2), 17);
}
