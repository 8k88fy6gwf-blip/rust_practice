fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }

#[test]
fn sha256_and_hmac_known_vectors() {
    assert_eq!(hex(&sha256(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    // RFC 4231 test case 2
    let mac = hmac_sha256(b"Jefe", b"what do ya want for nothing?");
    assert_eq!(hex(&mac), "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843");
}

#[test]
fn pbkdf2_rfc7914_vector_and_iteration_sensitivity() {
    let out = pbkdf2_hmac_sha256(b"passwd", b"salt", 1, 64);
    assert_eq!(hex(&out), "55ac046e56e3089fec1691c22544b605f94185216dde0465e68b9d57c20dacbc49ca9cccf179b645991664b39d77ef317c71b845b1e30bd509112041d3a19783");
    let out2 = pbkdf2_hmac_sha256(b"passwd", b"salt", 2, 64);
    assert_ne!(out, out2);
    let dk = pbkdf2_hmac_sha256(b"password", b"salt", 4096, 20);
    assert_eq!(dk.len(), 20);
}

#[test]
fn scrypt_rfc7914_vector_and_salt_sensitivity() {
    let out = scrypt(b"", b"", 16, 1, 1, 64);
    assert_eq!(hex(&out), "77d6576238657b203b19ca42c18a0497f16b4844e3074ae8dfdffa3fede21442fcd0069ded0948f8326a753a0fc81f17e8d3e0fb2e0d3628cf35e20c38d18906");
    let other = scrypt(b"", b"salt", 16, 1, 1, 64);
    assert_ne!(out, other);
    let out_p2 = scrypt(b"password", b"NaCl", 1024, 8, 16, 64);
    assert_eq!(hex(&out_p2), "fdbabe1c9d3472007856e7190d01e9fe7c6ad7cbc8237830e77376634b3731622eaf30d92e22a3886ff109279d9830dac727afb94a83ee6d8360cbdfa2cc0640");
}
