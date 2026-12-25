//! Project 16 — Local Password Manager & Encrypted Vault (Core Seal/Open) — Reference Solution
//!
//! Educational pure-`std` ARX-based authenticated keystream vault. In
//! production, always use audited crates (`argon2`, `chacha20poly1305`, `zeroize`).

/// Secret byte wrapper that overwrites its contents with zeroes on `Drop`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretBytes(Vec<u8>);

impl SecretBytes {
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    pub fn as_slice(&self) -> &[u8] {
        &self.0
    }
}

impl Drop for SecretBytes {
    fn drop(&mut self) {
        for b in &mut self.0 {
            unsafe {
                std::ptr::write_volatile(b, 0);
            }
        }
        std::sync::atomic::compiler_fence(std::sync::atomic::Ordering::SeqCst);
    }
}

/// Authenticated encrypted envelope: `nonce (16 B) || tag (16 B) || ciphertext`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VaultEnvelope {
    pub nonce: [u8; 16],
    pub tag: [u8; 16],
    pub ciphertext: Vec<u8>,
}

/// Errors returned when unlocking a vault envelope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VaultError {
    AuthenticationFailed,
}

fn mix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

fn derive_subkey(passphrase: &[u8], nonce: [u8; 16], domain: u64) -> [u64; 2] {
    let mut s0 = mix64(domain ^ 0x243f_6a88_85a3_08d3);
    let mut s1 = mix64(domain ^ 0x1319_8a2e_0370_7344);
    for &b in passphrase.iter().chain(nonce.iter()) {
        s0 = mix64(s0 ^ u64::from(b));
        s1 = mix64(s1 ^ s0.rotate_left(17));
    }
    for round in 0..64u64 {
        s0 = mix64(s0.wrapping_add(round) ^ s1);
        s1 = mix64(s1 ^ s0.rotate_left(23));
    }
    [s0, s1]
}

fn xor_keystream(key: [u64; 2], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut block = 0u64;
    for chunk in data.chunks(8) {
        let ks = mix64(key[0] ^ mix64(key[1].wrapping_add(block))).to_le_bytes();
        for (i, &b) in chunk.iter().enumerate() {
            out.push(b ^ ks[i]);
        }
        block += 1;
    }
    out
}

fn compute_tag(mac_key: [u64; 2], nonce: [u8; 16], ciphertext: &[u8]) -> [u8; 16] {
    let mut a = mac_key[0];
    let mut b = mac_key[1];
    for &byte in nonce.iter().chain(ciphertext.iter()) {
        a = mix64(a ^ u64::from(byte));
        b = mix64(b.wrapping_add(a));
    }
    a = mix64(a ^ ciphertext.len() as u64);
    b = mix64(b ^ a);
    let mut tag = [0u8; 16];
    tag[..8].copy_from_slice(&a.to_le_bytes());
    tag[8..].copy_from_slice(&b.to_le_bytes());
    tag
}

fn ct_eq(a: &[u8; 16], b: &[u8; 16]) -> bool {
    let mut diff = 0u8;
    for i in 0..16 {
        diff |= a[i] ^ b[i];
    }
    diff == 0
}

/// Encrypts and authenticates `plaintext` under `passphrase` and `nonce`.
pub fn seal(passphrase: &[u8], nonce: [u8; 16], plaintext: &[u8]) -> VaultEnvelope {
    let enc_key = derive_subkey(passphrase, nonce, 1);
    let mac_key = derive_subkey(passphrase, nonce, 2);
    let ciphertext = xor_keystream(enc_key, plaintext);
    let tag = compute_tag(mac_key, nonce, &ciphertext);
    VaultEnvelope {
        nonce,
        tag,
        ciphertext,
    }
}

/// Verifies the MAC in constant time and decrypts `env` under `passphrase`.
pub fn open(passphrase: &[u8], env: &VaultEnvelope) -> Result<SecretBytes, VaultError> {
    let enc_key = derive_subkey(passphrase, env.nonce, 1);
    let mac_key = derive_subkey(passphrase, env.nonce, 2);
    let expected = compute_tag(mac_key, env.nonce, &env.ciphertext);
    if !ct_eq(&expected, &env.tag) {
        return Err(VaultError::AuthenticationFailed);
    }
    Ok(SecretBytes::new(xor_keystream(enc_key, &env.ciphertext)))
}
