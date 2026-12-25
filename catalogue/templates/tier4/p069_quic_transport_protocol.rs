//! Project 69: QUIC Transport Protocol Implementation
//!
//! RFC 9000 Section 16 variable-length integer codec, `STREAM` frame codec,
//! and out-of-order stream byte reassembler.

/// Maximum value representable as a QUIC 62-bit variable-length integer (`2^62 - 1`).
pub const VARINT_MAX: u64 = (1 << 62) - 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuicError {
    VarintOverflow(u64),
    UnexpectedEof,
}

/// Returns the encoded byte length (1, 2, 4, or 8) of a QUIC variable-length integer.
pub fn varint_len(value: u64) -> Result<usize, QuicError> {
    let _ = value;
    todo!("return 1, 2, 4, or 8 based on RFC 9000 Table 4")
}

/// Encodes `value` in RFC 9000 variable-length format, appending to `out`.
pub fn encode_varint(value: u64, out: &mut Vec<u8>) -> Result<usize, QuicError> {
    let _ = (value, out);
    todo!("encode 2-bit length prefix + big-endian value")
}

/// Decodes one RFC 9000 variable-length integer, returning `(value, bytes_consumed)`.
pub fn decode_varint(buf: &[u8]) -> Result<(u64, usize), QuicError> {
    let _ = buf;
    todo!("read 2-bit prefix and decode big-endian value")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamFrame {
    pub stream_id: u64,
    pub offset: u64,
    pub data: Vec<u8>,
    pub fin: bool,
}

impl StreamFrame {
    pub fn encode(&self) -> Result<Vec<u8>, QuicError> {
        todo!("encode frame type byte (0x0E / 0x0F), stream_id, offset, len, data")
    }

    pub fn decode(buf: &[u8]) -> Result<(Self, usize), QuicError> {
        let _ = buf;
        todo!("decode STREAM frame")
    }
}

/// Reassembles possibly out-of-order/overlapping stream chunks into a contiguous byte stream.
#[derive(Default)]
pub struct StreamAssembler {
    // Internal state goes here.
}

impl StreamAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a chunk at `offset`. Marks end-of-stream if `fin` is true.
    pub fn push(&mut self, offset: u64, data: &[u8], fin: bool) {
        let _ = (offset, data, fin);
        todo!("buffer chunk and advance contiguous frontier")
    }

    /// Returns newly contiguous bytes ready to be read.
    pub fn read_contiguous(&mut self) -> Vec<u8> {
        todo!("drain contiguous bytes from current offset")
    }

    /// Returns true once `fin` was seen and all bytes up to `fin_offset` are read.
    pub fn is_finished(&self) -> bool {
        todo!("check whether stream reached EOF and buffer drained")
    }
}
