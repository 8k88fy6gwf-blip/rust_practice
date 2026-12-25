//! ALG-08: Deflate (Canonical Huffman) & Adler-32 Checksum.
//!
//! Pure-`std` implementations of the RFC 1950 Adler-32 rolling checksum and
//! RFC 1951 canonical Huffman code-length & code assignment.

/// Compute the RFC 1950 Adler-32 checksum over `data`.
pub fn adler32(data: &[u8]) -> u32 {
    let _ = data;
    todo!()
}

/// Build Huffman code bit-lengths for a slice of symbol frequencies.
///
/// Symbols with zero frequency receive length `0`. When exactly one symbol has
/// non-zero frequency, it receives length `1`.
pub fn huffman_code_lengths(freqs: &[u64]) -> Vec<u8> {
    let _ = freqs;
    todo!()
}

/// Assign canonical MSB-first Huffman codes `(code, bit_len)` from bit-lengths
/// following RFC 1951 Section 3.2.2.
///
/// Symbols with bit-length `0` map to `None`.
pub fn canonical_huffman_codes(lengths: &[u8]) -> Vec<Option<(u32, u8)>> {
    let _ = lengths;
    todo!()
}
