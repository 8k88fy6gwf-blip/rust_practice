//! Starter for SHA-256, HMAC, PBKDF2 and scrypt.

pub fn sha256(data: &[u8]) -> [u8; 32] { todo!() }
pub fn hmac_sha256(key: &[u8], message: &[u8]) -> [u8; 32] { todo!() }
pub fn pbkdf2_hmac_sha256(password: &[u8], salt: &[u8], iterations: u32, dk_len: usize) -> Vec<u8> { todo!() }
pub fn scrypt(password: &[u8], salt: &[u8], n: usize, r: usize, p: usize, dk_len: usize) -> Vec<u8> { todo!() }
