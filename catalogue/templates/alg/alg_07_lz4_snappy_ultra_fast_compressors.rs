//! ALG-07: LZ4-Style Ultra-Fast Block Compressor.
//!
//! Pure-`std` LZ4-inspired block encoder and decoder using a 4-byte hash table
//! for match finding, token-nibble framing with extended length bytes, and
//! overlapping byte-copy semantics.

/// Errors returned while decoding a compressed block.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lz4Error {
    Truncated,
    InvalidOffset,
    OutputOverflow,
}

/// Compress `input` into an LZ4-style token block.
pub fn lz4_compress(input: &[u8]) -> Vec<u8> {
    let _ = input;
    todo!()
}

/// Decompress an LZ4-style token block with an explicit upper bound
/// `max_output_len`.
pub fn lz4_decompress(compressed: &[u8], max_output_len: usize) -> Result<Vec<u8>, Lz4Error> {
    let _ = (compressed, max_output_len);
    todo!()
}
