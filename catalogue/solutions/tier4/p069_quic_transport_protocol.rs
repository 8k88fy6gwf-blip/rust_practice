//! Project 69: QUIC Transport Protocol Implementation
//!
//! RFC 9000 Section 16 variable-length integer codec, `STREAM` frame codec,
//! and out-of-order stream byte reassembler.

use std::collections::BTreeMap;

/// Maximum value representable as a QUIC 62-bit variable-length integer (`2^62 - 1`).
pub const VARINT_MAX: u64 = (1 << 62) - 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuicError {
    VarintOverflow(u64),
    UnexpectedEof,
}

/// Returns the encoded byte length (1, 2, 4, or 8) of a QUIC variable-length integer.
pub fn varint_len(value: u64) -> Result<usize, QuicError> {
    if value <= 63 {
        Ok(1)
    } else if value <= 16_383 {
        Ok(2)
    } else if value <= 1_073_741_823 {
        Ok(4)
    } else if value <= VARINT_MAX {
        Ok(8)
    } else {
        Err(QuicError::VarintOverflow(value))
    }
}

/// Encodes `value` in RFC 9000 variable-length format, appending to `out`.
pub fn encode_varint(value: u64, out: &mut Vec<u8>) -> Result<usize, QuicError> {
    let len = varint_len(value)?;
    match len {
        1 => out.push(value as u8),
        2 => {
            let b = (value as u16) | (0b01 << 14);
            out.extend_from_slice(&b.to_be_bytes());
        }
        4 => {
            let b = (value as u32) | (0b10 << 30);
            out.extend_from_slice(&b.to_be_bytes());
        }
        8 => {
            let b = value | (0b11 << 62);
            out.extend_from_slice(&b.to_be_bytes());
        }
        _ => unreachable!(),
    }
    Ok(len)
}

/// Decodes one RFC 9000 variable-length integer, returning `(value, bytes_consumed)`.
pub fn decode_varint(buf: &[u8]) -> Result<(u64, usize), QuicError> {
    let first = *buf.first().ok_or(QuicError::UnexpectedEof)?;
    let prefix = first >> 6;
    let len = 1usize << prefix;
    if buf.len() < len {
        return Err(QuicError::UnexpectedEof);
    }
    let mut val = (first & 0x3F) as u64;
    for &b in &buf[1..len] {
        val = (val << 8) | b as u64;
    }
    Ok((val, len))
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
        let mut out = Vec::with_capacity(16 + self.data.len());
        let ty = if self.fin { 0x0F } else { 0x0E }; // OFF=1, LEN=1, FIN=fin
        out.push(ty);
        encode_varint(self.stream_id, &mut out)?;
        encode_varint(self.offset, &mut out)?;
        encode_varint(self.data.len() as u64, &mut out)?;
        out.extend_from_slice(&self.data);
        Ok(out)
    }

    pub fn decode(buf: &[u8]) -> Result<(Self, usize), QuicError> {
        let ty = *buf.first().ok_or(QuicError::UnexpectedEof)?;
        let fin = (ty & 0x01) != 0;
        let mut pos = 1;
        let (stream_id, n) = decode_varint(&buf[pos..])?;
        pos += n;
        let (offset, n) = decode_varint(&buf[pos..])?;
        pos += n;
        let (data_len, n) = decode_varint(&buf[pos..])?;
        pos += n;
        let end = pos
            .checked_add(data_len as usize)
            .filter(|&e| e <= buf.len())
            .ok_or(QuicError::UnexpectedEof)?;
        let data = buf[pos..end].to_vec();
        Ok((
            StreamFrame {
                stream_id,
                offset,
                data,
                fin,
            },
            end,
        ))
    }
}

/// Reassembles possibly out-of-order/overlapping stream chunks into a contiguous byte stream.
#[derive(Default)]
pub struct StreamAssembler {
    next_offset: u64,
    buffered: BTreeMap<u64, u8>,
    fin_offset: Option<u64>,
}

impl StreamAssembler {
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a chunk at `offset`. Marks end-of-stream if `fin` is true.
    pub fn push(&mut self, offset: u64, data: &[u8], fin: bool) {
        if fin {
            self.fin_offset = Some(offset + data.len() as u64);
        }
        for (i, &byte) in data.iter().enumerate() {
            let pos = offset + i as u64;
            if pos >= self.next_offset {
                self.buffered.entry(pos).or_insert(byte);
            }
        }
    }

    /// Returns newly contiguous bytes ready to be read.
    pub fn read_contiguous(&mut self) -> Vec<u8> {
        let mut out = Vec::new();
        while let Some(byte) = self.buffered.remove(&self.next_offset) {
            out.push(byte);
            self.next_offset += 1;
        }
        out
    }

    /// Returns true once `fin` was seen and all bytes up to `fin_offset` are read.
    pub fn is_finished(&self) -> bool {
        matches!(self.fin_offset, Some(end) if self.next_offset >= end)
    }
}
