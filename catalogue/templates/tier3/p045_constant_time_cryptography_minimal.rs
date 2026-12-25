//! Project 45: Constant-Time Cryptography & Minimal TLS 1.3
//!
//! Implement branchless constant-time comparison/selection alongside SHA-256,
//! HMAC-SHA256, and HKDF (RFC 5869) extract/expand.

/// Constant-time equality comparison for two byte slices.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    let _ = (a, b);
    todo!("implement branchless XOR-OR fold")
}

/// Branchless select: returns `a` if `choice` is true, else `b`.
pub fn ct_select(choice: bool, a: u8, b: u8) -> u8 {
    let _ = (choice, a, b);
    todo!("implement branchless bitmask select")
}

/// Computes SHA-256 digest (FIPS 180-4).
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let _ = data;
    todo!("implement SHA-256")
}

/// Computes HMAC-SHA256 (RFC 2104).
pub fn hmac_sha256(key: &[u8], msg: &[u8]) -> [u8; 32] {
    let _ = (key, msg);
    todo!("implement HMAC-SHA256")
}

/// HKDF-Extract(salt, ikm) -> PRK (RFC 5869).
pub fn hkdf_extract(salt: &[u8], ikm: &[u8]) -> [u8; 32] {
    let _ = (salt, ikm);
    todo!("implement HKDF-Extract")
}

/// HKDF-Expand(prk, info, length) -> OKM (RFC 5869).
pub fn hkdf_expand(prk: &[u8; 32], info: &[u8], length: usize) -> Vec<u8> {
    let _ = (prk, info, length);
    todo!("implement HKDF-Expand")
}
