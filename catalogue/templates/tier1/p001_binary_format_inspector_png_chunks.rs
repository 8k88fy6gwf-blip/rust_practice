//! Project 01 — Binary Format Inspector (PNG Chunks)
//!
//! Zero-copy PNG signature and chunk decoder over `&[u8]`.
//! No payload bytes are copied into heap buffers; every `Chunk<'a>` borrows
//! directly from the input slice.

/// Standard 8-byte PNG file signature.
pub const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];

/// A single PNG chunk borrowing its type tag and payload from the source buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chunk<'a> {
    pub chunk_type: [u8; 4],
    pub data: &'a [u8],
    pub crc: u32,
}

impl<'a> Chunk<'a> {
    /// Returns the 4-byte ASCII chunk type name if it is valid UTF-8.
    pub fn type_str(&self) -> Option<&str> {
        todo!("return UTF-8 view of self.chunk_type")
    }

    /// Returns `true` if the chunk's stored CRC32 matches the computed IEEE CRC32
    /// over `chunk_type` followed by `data`.
    pub fn has_valid_crc(&self) -> bool {
        todo!("compare self.crc against crc32(&self.chunk_type, self.data)")
    }
}

/// Errors produced when inspecting a PNG byte slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PngError {
    /// Input is shorter than 8 bytes or does not start with `PNG_SIGNATURE`.
    InvalidSignature,
    /// Input ended before a full chunk header, payload, or CRC could be read.
    UnexpectedEof,
    /// A chunk's declared payload length exceeds `usize` or available bytes.
    InvalidLength,
    /// A chunk's CRC32 checksum did not match its type and payload.
    CrcMismatch { chunk_type: [u8; 4], expected: u32, actual: u32 },
}

/// Computes the standard IEEE 802.3 CRC32 used by PNG chunks over `chunk_type` and `data`.
pub fn crc32(chunk_type: &[u8; 4], data: &[u8]) -> u32 {
    todo!("implement CRC32 (polynomial 0xEDB88320)")
}

/// Parses all PNG chunks from `input` without copying chunk payload bytes.
///
/// If `verify_crc` is `true`, returns `PngError::CrcMismatch` on the first bad checksum.
pub fn parse_png_chunks<'a>(input: &'a [u8], verify_crc: bool) -> Result<Vec<Chunk<'a>>, PngError> {
    todo!("verify signature, then slice length/type/data/crc until EOF")
}
