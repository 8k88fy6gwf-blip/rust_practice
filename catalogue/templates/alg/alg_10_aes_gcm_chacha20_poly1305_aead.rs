//! ALG-10: ChaCha20 Quarter-Round & RFC 8439 Block Function.
//!
//! Pure-`std` implementation of the ChaCha20 stream cipher core (RFC 8439):
//! ARX quarter-round, 20-round block generator, and XOR keystream encryption.

/// Perform the RFC 8439 ChaCha20 quarter-round on indices `(a, b, c, d)`.
pub fn quarter_round(state: &mut [u32; 16], a: usize, b: usize, c: usize, d: usize) {
    let _ = (state, a, b, c, d);
    todo!()
}

/// Generate a 64-byte ChaCha20 keystream block for `(key, counter, nonce)`
/// following RFC 8439 Section 2.3.
pub fn chacha20_block(key: &[u8; 32], counter: u32, nonce: &[u8; 12]) -> [u8; 64] {
    let _ = (key, counter, nonce);
    todo!()
}

/// Encrypt or decrypt `data` by XORing with the ChaCha20 keystream starting at
/// `initial_counter`.
pub fn chacha20_xor(
    key: &[u8; 32],
    initial_counter: u32,
    nonce: &[u8; 12],
    data: &[u8],
) -> Vec<u8> {
    let _ = (key, initial_counter, nonce, data);
    todo!()
}
