//! ALG-13: FIPS 180-4 SHA-256 Cryptographic Hash.
//!
//! Pure-`std` streaming SHA-256 implementation (Merkle-Damgård padding,
//! 64-word message schedule, and 64-round compression function).

/// Streaming FIPS 180-4 SHA-256 hasher.
#[derive(Debug, Clone)]
pub struct Sha256 {
    state: [u32; 8],
    buffer: [u8; 64],
    buf_len: usize,
    total_bits: u64,
}

impl Default for Sha256 {
    fn default() -> Self {
        Self::new()
    }
}

impl Sha256 {
    /// Initialize a new SHA-256 state with the standard IV.
    pub fn new() -> Self {
        todo!()
    }

    /// Feed additional bytes into the hasher.
    pub fn update(&mut self, data: &[u8]) {
        let _ = data;
        todo!()
    }

    /// Finalize padding and return the 32-byte digest.
    pub fn finalize(self) -> [u8; 32] {
        let _ = self;
        todo!()
    }
}

/// Compute the SHA-256 digest of a byte slice in one call.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let _ = data;
    todo!()
}
