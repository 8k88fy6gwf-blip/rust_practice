#[test]
fn pedersen_hiding_and_binding_behavior() {
    let c1 = pedersen_commit(7, 1);
    let c2 = pedersen_commit(7, 2);
    assert_ne!(c1, c2, "different blinding should hide message");
    assert!(pedersen_verify(c1, 7, 1));
    assert!(!pedersen_verify(c1, 8, 1));
    assert!(!pedersen_verify(c1, 7, 2));
    assert_eq!(pedersen_commit(7, 0), pow_mod(2, 7, 23));
    // Pedersen is additively homomorphic.
    let c3 = pedersen_commit(3, 0);
    let c4 = pedersen_commit(4, 0);
    assert_eq!((c3 * c4) % 23, pedersen_commit(7, 0));
}

#[test]
fn schnorr_completeness_soundness_and_unforgeability() {
    let (x, pk) = schnorr_keypair(5);
    let msg = b"transfer 10 coins to bob";
    let sig = schnorr_sign(msg, x, &pk);
    assert!(schnorr_verify(msg, &pk, &sig));
    assert!(!schnorr_verify(b"transfer 100 coins", &pk, &sig));
    let forged = SchnorrSignature { e: sig.e, s: (sig.s + 1) % pk.q };
    assert!(!schnorr_verify(msg, &pk, &forged));
    let (_wrong_x, other_pk) = schnorr_keypair(6);
    assert!(!schnorr_verify(msg, &other_pk, &sig));
    let sig2 = schnorr_sign(msg, x, &pk);
    assert_eq!(sig, sig2, "deterministic nonce");
}

#[test]
fn malformed_signatures_are_rejected() {
    let (_, pk) = schnorr_keypair(2);
    let bad = SchnorrSignature { e: 0, s: 1 };
    assert!(!schnorr_verify(b"m", &pk, &bad));
    let bad2 = SchnorrSignature { e: 1, s: pk.q };
    assert!(!schnorr_verify(b"m", &pk, &bad2));
    let bad3 = SchnorrSignature { e: pk.q, s: 1 };
    assert!(!schnorr_verify(b"m", &pk, &bad3));
}
