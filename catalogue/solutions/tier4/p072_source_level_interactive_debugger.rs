//! Project 72: Source-Level Interactive Debugger
//!
//! DWARF ULEB128/SLEB128 varint codecs, line-table address lookup, and
//! software INT3 (`0xCC`) breakpoint patcher.

use std::collections::HashMap;

pub const INT3: u8 = 0xCC;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DwarfError {
    Truncated,
    Overflow,
    OutOfBounds(usize),
    NotFound(usize),
}

/// Decodes an unsigned LEB128 integer, returning `(value, bytes_consumed)`.
pub fn decode_uleb128(bytes: &[u8]) -> Result<(u64, usize), DwarfError> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        let low = (byte & 0x7F) as u64;
        if shift >= 64 || (shift == 63 && low > 1) {
            return Err(DwarfError::Overflow);
        }
        result |= low << shift;
        if (byte & 0x80) == 0 {
            return Ok((result, i + 1));
        }
        shift += 7;
    }
    Err(DwarfError::Truncated)
}

/// Encodes an unsigned 64-bit integer in ULEB128 format.
pub fn encode_uleb128(mut value: u64, out: &mut Vec<u8>) -> usize {
    let start = out.len();
    loop {
        let mut byte = (value & 0x7F) as u8;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if value == 0 {
            break;
        }
    }
    out.len() - start
}

/// Decodes a signed LEB128 integer with sign extension.
pub fn decode_sleb128(bytes: &[u8]) -> Result<(i64, usize), DwarfError> {
    let mut result: i64 = 0;
    let mut shift: u32 = 0;
    for (i, &byte) in bytes.iter().enumerate() {
        let low = (byte & 0x7F) as i64;
        if shift == 63 && byte != 0x00 && byte != 0x7F {
            return Err(DwarfError::Overflow);
        }
        if shift >= 64 {
            return Err(DwarfError::Overflow);
        }
        result |= low << shift;
        shift += 7;
        if (byte & 0x80) == 0 {
            if shift < 64 && (byte & 0x40) != 0 {
                result |= !0i64 << shift;
            }
            return Ok((result, i + 1));
        }
    }
    Err(DwarfError::Truncated)
}

/// Encodes a signed 64-bit integer in SLEB128 format.
pub fn encode_sleb128(mut value: i64, out: &mut Vec<u8>) -> usize {
    let start = out.len();
    loop {
        let byte = (value & 0x7F) as u8;
        value >>= 7;
        let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
        out.push(if done { byte } else { byte | 0x80 });
        if done {
            break;
        }
    }
    out.len() - start
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEntry {
    pub addr: u64,
    pub file: String,
    pub line: u32,
}

/// Finds the line entry with the greatest `addr <= target`. Assumes `table` is sorted by `addr`.
pub fn lookup_source(table: &[LineEntry], target: u64) -> Option<&LineEntry> {
    let idx = table.partition_point(|e| e.addr <= target);
    if idx == 0 {
        None
    } else {
        Some(&table[idx - 1])
    }
}

/// Tracks patched INT3 (`0xCC`) software breakpoints inside a simulated code buffer.
#[derive(Default)]
pub struct BreakpointTable {
    saved: HashMap<usize, u8>,
}

impl BreakpointTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, mem: &mut [u8], addr: usize) -> Result<u8, DwarfError> {
        let slot = mem.get_mut(addr).ok_or(DwarfError::OutOfBounds(addr))?;
        if let Some(&orig) = self.saved.get(&addr) {
            return Ok(orig);
        }
        let orig = *slot;
        *slot = INT3;
        self.saved.insert(addr, orig);
        Ok(orig)
    }

    pub fn remove(&mut self, mem: &mut [u8], addr: usize) -> Result<u8, DwarfError> {
        let slot = mem.get_mut(addr).ok_or(DwarfError::OutOfBounds(addr))?;
        let orig = self.saved.remove(&addr).ok_or(DwarfError::NotFound(addr))?;
        *slot = orig;
        Ok(orig)
    }

    pub fn active_count(&self) -> usize {
        self.saved.len()
    }
}
