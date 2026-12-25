//! Project 09 — Huffman & LZ77 Compression Utility (LZ77 Core)
//!
//! Sliding-window LZ77 compressor and decompressor with literal/back-reference
//! tokens and full validation on corrupt streams.

/// A single token in an LZ77 compressed stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LzToken {
    /// Emits a single literal byte.
    Literal(u8),
    /// Copies `len` bytes starting `dist` bytes behind the current output cursor.
    /// `len` may exceed `dist` (run-length style overlapping copy).
    Match { dist: usize, len: usize },
}

/// Compresses `input` using a sliding window of `window_size` bytes and minimum
/// match length of 3 bytes.
pub fn lz77_compress(input: &[u8], window_size: usize) -> Vec<LzToken> {
    todo!("scan sliding window for longest match >= 3 bytes, else emit Literal")
}

/// Decompresses an LZ77 token stream, returning `Err` on invalid back-references.
pub fn lz77_decompress(tokens: &[LzToken]) -> Result<Vec<u8>, String> {
    todo!("emit literals and byte-by-byte back-reference copies (supporting overlap)")
}
