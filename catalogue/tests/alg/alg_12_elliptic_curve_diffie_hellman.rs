fn decode_hex_32(hex: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

#[test]
fn field_arithmetic_identities_and_inverse() {
    let a = Fe::from_bytes(&decode_hex_32(
        "e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c",
    ));
    let b = Fe::from_bytes(&decode_hex_32(
        "a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4",
    ));

    // (a + b) - b == a
    assert_eq!(a.add(b).sub(b).to_bytes(), a.to_bytes());
    // a * a^-1 == 1
    assert_eq!(a.mul(a.inv()).to_bytes(), Fe::ONE.to_bytes());
    // p == 0 mod p (2^255 - 19)
    let p_bytes = decode_hex_32(
        "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
    );
    assert_eq!(Fe::from_bytes(&p_bytes).to_bytes(), [0u8; 32]);
}

#[test]
fn rfc7748_test_vector_1() {
    let scalar = decode_hex_32("a546e36bf0527c9d3b16154b82465edd62144c0ac1fc5a18506a2244ba449ac4");
    let u = decode_hex_32("e6db6867583030db3594c1a424b15f7c726624ec26b3353b10a903a6d0ab1c4c");
    let expected =
        decode_hex_32("c3da55379de9c6908e94ea4df28d084f32eccf03491c71f754b4075577a28552");
    assert_eq!(x25519(&scalar, &u), expected);
}

#[test]
fn diffie_hellman_key_agreement() {
    let base_point = {
        let mut g = [0u8; 32];
        g[0] = 9;
        g
    };
    let alice_priv = decode_hex_32("77076d0a7318a57d3c16c17251b26645df4c2f87ebc0992ab177fba51db92c2a");
    let bob_priv = decode_hex_32("5dab087e624a8a4b79e17f8b83800ee66f3bb1292618b6fd1c2f8b27ff88e0eb");

    let alice_pub = x25519(&alice_priv, &base_point);
    let bob_pub = x25519(&bob_priv, &base_point);
    let shared_ab = x25519(&alice_priv, &bob_pub);
    let shared_ba = x25519(&bob_priv, &alice_pub);

    let expected_shared =
        decode_hex_32("4a5d9d5ba4ce2de1728e3bf480350f25e07e21c947d19e3376f09b3c1e161742");
    assert_eq!(shared_ab, shared_ba);
    assert_eq!(shared_ab, expected_shared);
}
