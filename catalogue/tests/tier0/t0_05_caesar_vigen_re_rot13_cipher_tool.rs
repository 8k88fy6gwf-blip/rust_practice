#[test]
fn caesar_wraps_and_preserves_case_and_utf8() {
    assert_eq!(caesar("Hello, World! é", 3), "Khoor, Zruog! é");
    assert_eq!(caesar("Khoor, Zruog! é", -3), "Hello, World! é");
    assert_eq!(caesar("xyz", 29), "abc");
}

#[test]
fn rot13_is_self_inverse() {
    let msg = "Rust 2021 — Safe & Fast!";
    assert_eq!(rot13(&rot13(msg)), msg);
    assert_eq!(rot13("uryyb"), "hello");
}

#[test]
fn vigenere_round_trip() {
    let msg = "Attack at dawn, 05:00!";
    let enc = vigenere(msg, "LEMON", false).unwrap();
    assert_eq!(enc, "Lxfopv ef rnhr, 05:00!");
    assert_eq!(vigenere(&enc, "lemon", true).unwrap(), msg);
}

#[test]
fn vigenere_rejects_bad_keys() {
    assert_eq!(vigenere("abc", "", false), Err(CipherError::EmptyKey));
    assert_eq!(
        vigenere("abc", "ab3", false),
        Err(CipherError::InvalidKeyChar('3'))
    );
}
