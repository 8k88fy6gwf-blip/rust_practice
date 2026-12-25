#[test]
fn gf256_field_axioms() {
    assert_eq!(gf_inv(0), None);
    for a in 1u8..=255 {
        let inv = gf_inv(a).unwrap();
        assert_eq!(gf_mul(a, inv), 1);
    }
    // Distributivity check: a * (b + c) == a*b + a*c
    assert_eq!(
        gf_mul(0x57, gf_add(0x83, 0x13)),
        gf_add(gf_mul(0x57, 0x83), gf_mul(0x57, 0x13))
    );
    // Generator 2 has multiplicative order 255 for primitive poly 0x11d.
    assert_eq!(gf_pow(2, 255), 1);
    assert_ne!(gf_pow(2, 85), 1);
}

#[test]
fn poly_eval_matches_horner() {
    // p(x) = 3x^2 + 5x + 7 over GF(2^8)
    let coeffs = [3u8, 5, 7];
    let x = 2u8;
    let manual = gf_add(gf_add(gf_mul(3, gf_mul(x, x)), gf_mul(5, x)), 7);
    assert_eq!(poly_eval(&coeffs, x), manual);
}

#[test]
fn clean_reed_solomon_codeword_has_zero_syndromes() {
    let data = b"hello rust rs!";
    let nsym = 10;
    let codeword = rs_encode(data, nsym);
    assert_eq!(codeword.len(), data.len() + nsym);
    assert_eq!(&codeword[..data.len()], &data[..]);
    assert_eq!(rs_syndromes(&codeword, nsym), vec![0u8; nsym]);
}

#[test]
fn corrupted_codeword_produces_nonzero_syndromes() {
    let data = b"error-correcting";
    let nsym = 8;
    let mut codeword = rs_encode(data, nsym);
    codeword[3] ^= 0x5A;
    codeword[19] ^= 0x01;
    let syn = rs_syndromes(&codeword, nsym);
    assert!(syn.iter().any(|&s| s != 0));
}
