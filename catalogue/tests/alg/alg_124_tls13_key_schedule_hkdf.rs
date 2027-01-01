use super::*;

#[test]
fn sha256_and_hkdf_rfc5869_vector() {
    assert_eq!(sha256(b"abc")[0], 0xba);
    let ikm = [0x0bu8; 22];
    let salt: Vec<u8> = (0..=12u8).collect();
    let info: Vec<u8> = (0xf0u8..=0xf9u8).collect();
    let prk = hkdf_extract(&salt, &ikm);
    let okm = hkdf_expand(&prk, &info, 42);
    let expected: [u8; 42] = [
        0x3c,0xb2,0x5f,0x25,0xfa,0xac,0xd5,0x7a,0x90,0x43,0x4f,0x64,0xd0,0x36,0x2f,0x2a,
        0x2d,0x2d,0x0a,0x90,0xcf,0x1a,0x5a,0x4c,0x5d,0xb0,0x2d,0x56,0xec,0xc4,0xc5,0xbf,
        0x34,0x00,0x72,0x08,0xd5,0xb8,0x87,0x18,0x58,0x65,
    ];
    assert_eq!(okm, expected);
}

#[test]
fn tls13_schedule_derives_distinct_secrets_and_traffic_keys() {
    let shared = sha256(b"shared-secret");
    let transcript = sha256(b"client-hello-server-hello");
    let ks = Tls13KeySchedule::derive(&shared, &transcript);
    assert_ne!(ks.early_secret, ks.handshake_secret);
    assert_ne!(ks.client_handshake_traffic_secret, ks.server_handshake_traffic_secret);
    assert_ne!(ks.client_application_traffic_secret_0, ks.server_application_traffic_secret_0);
    assert_ne!(ks.exporter_master_secret, ks.resumption_master_secret);
    let (key, iv) = Tls13KeySchedule::traffic_key_and_iv(&ks.client_application_traffic_secret_0);
    assert_eq!(key.len(), 16);
    assert_eq!(iv.len(), 12);
    let (key2, iv2) = Tls13KeySchedule::traffic_key_and_iv(&ks.server_application_traffic_secret_0);
    assert_ne!(key, key2);
    assert_ne!(iv, iv2);
    let changed = Tls13KeySchedule::derive(&shared, &sha256(b"other transcript"));
    assert_eq!(changed.master_secret, ks.master_secret, "master secret depends on shared secret, not transcript");
    assert_ne!(changed.client_application_traffic_secret_0, ks.client_application_traffic_secret_0);
}

#[test]
fn label_context_and_key_update_behaviour() {
    let secret = sha256(b"secret");
    let a = hkdf_expand_label(&secret, "key", b"", 16);
    let b = hkdf_expand_label(&secret, "iv", b"", 12);
    assert_eq!(a.len(), 16);
    assert_eq!(b.len(), 12);
    assert_ne!(a[..12], b[..]);
    let c = hkdf_expand_label(&secret, "key", b"ctx", 16);
    assert_ne!(a, c);
    let updated = Tls13KeySchedule::update_traffic_secret(&secret);
    assert_ne!(updated, secret);
    assert_ne!(Tls13KeySchedule::update_traffic_secret(&updated), updated);
    let prefix = hkdf_expand_label(&secret, "x", b"", 4);
    assert_eq!(prefix.len(), 4);
}
