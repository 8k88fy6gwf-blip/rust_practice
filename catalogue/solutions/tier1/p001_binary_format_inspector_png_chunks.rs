//! Project 01 — Binary Format Inspector (PNG Chunks) — Reference Solution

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
        std::str::from_utf8(&self.chunk_type).ok()
    }

    /// Returns `true` if the chunk's stored CRC32 matches the computed IEEE CRC32
    /// over `chunk_type` followed by `data`.
    pub fn has_valid_crc(&self) -> bool {
        crc32(&self.chunk_type, self.data) == self.crc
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
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in chunk_type.iter().chain(data.iter()) {
        crc ^= u32::from(b);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

/// Parses all PNG chunks from `input` without copying chunk payload bytes.
///
/// If `verify_crc` is `true`, returns `PngError::CrcMismatch` on the first bad checksum.
pub fn parse_png_chunks<'a>(input: &'a [u8], verify_crc: bool) -> Result<Vec<Chunk<'a>>, PngError> {
    if input.len() < PNG_SIGNATURE.len() || input[..8] != PNG_SIGNATURE {
        return Err(PngError::InvalidSignature);
    }

    let mut rest = &input[8..];
    let mut chunks = Vec::new();

    while !rest.is_empty() {
        if rest.len() < 12 {
            return Err(PngError::UnexpectedEof);
        }
        let len = u32::from_be_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
        let chunk_type = [rest[4], rest[5], rest[6], rest[7]];
        rest = &rest[8..];

        let total_needed = len.checked_add(4).ok_or(PngError::InvalidLength)?;
        if rest.len() < total_needed {
            return Err(PngError::UnexpectedEof);
        }

        let data = &rest[..len];
        let crc = u32::from_be_bytes([rest[len], rest[len + 1], rest[len + 2], rest[len + 3]]);
        rest = &rest[total_needed..];

        if verify_crc {
            let actual = crc32(&chunk_type, data);
            if actual != crc {
                return Err(PngError::CrcMismatch {
                    chunk_type,
                    expected: crc,
                    actual,
                });
            }
        }

        chunks.push(Chunk {
            chunk_type,
            data,
            crc,
        });
    }

    Ok(chunks)
}
