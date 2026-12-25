#[test]
fn seal_and_open_round_trip() {
    let nonce = [7u8; 16];
    let pt = b"hunter2-super-secret";
    let env = seal(b"master-pass", nonce, pt);
    assert_ne!(env.ciphertext.as_slice(), pt);
    let opened = open(b"master-pass", &env).unwrap();
    assert_eq!(opened.as_slice(), pt);
}

#[test]
fn different_nonces_produce_different_ciphertexts() {
    let e1 = seal(b"pw", [1u8; 16], b"same secret");
    let e2 = seal(b"pw", [2u8; 16], b"same secret");
    assert_ne!(e1.ciphertext, e2.ciphertext);
    assert_ne!(e1.tag, e2.tag);
}

#[test]
fn rejects_wrong_passphrase_and_tampering() {
    let mut env = seal(b"right", [3u8; 16], b"vault data");
    assert_eq!(open(b"wrong", &env), Err(VaultError::AuthenticationFailed));
    env.ciphertext[0] ^= 0x01;
    assert_eq!(open(b"right", &env), Err(VaultError::AuthenticationFailed));
}

#[test]
fn handles_empty_plaintext() {
    let env = seal(b"pw", [0u8; 16], b"");
    assert!(env.ciphertext.is_empty());
    let opened = open(b"pw", &env).unwrap();
    assert!(opened.as_slice().is_empty());
}
