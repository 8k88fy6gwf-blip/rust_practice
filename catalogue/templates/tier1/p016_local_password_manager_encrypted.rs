//! Project 16 — Local Password Manager & Encrypted Vault (Core Seal/Open)
//!
//! Pure-`std` authenticated keystream vault demonstrating key derivation,
//! nonce-scoped encryption, constant-time MAC verification, and zeroizing
//! secret buffers on `Drop`.
//!
//! NOTE: This is an educational pure-`std` construction. In production, use
//! audited crates such as `argon2`, `chacha20poly1305`, and `zeroize`.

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
        todo!("overwrite every byte in self.0 using volatile write")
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

/// Encrypts and authenticates `plaintext` under `passphrase` and `nonce`.
pub fn seal(passphrase: &[u8], nonce: [u8; 16], plaintext: &[u8]) -> VaultEnvelope {
    todo!("derive enc/mac keys, XOR with keystream, compute 16-byte MAC tag")
}

/// Verifies the MAC in constant time and decrypts `env` under `passphrase`.
pub fn open(passphrase: &[u8], env: &VaultEnvelope) -> Result<SecretBytes, VaultError> {
    todo!("verify tag in constant time before XORing ciphertext back to SecretBytes")
}
