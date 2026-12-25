//! Project 72: Source-Level Interactive Debugger
//!
//! DWARF ULEB128/SLEB128 varint codecs, line-table address lookup, and
//! software INT3 (`0xCC`) breakpoint patcher.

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
    let _ = bytes;
    todo!("decode 7-bit little-endian chunks with continuation bit 0x80")
}

/// Encodes an unsigned 64-bit integer in ULEB128 format.
pub fn encode_uleb128(value: u64, out: &mut Vec<u8>) -> usize {
    let _ = (value, out);
    todo!("encode ULEB128 bytes")
}

/// Decodes a signed LEB128 integer with sign extension.
pub fn decode_sleb128(bytes: &[u8]) -> Result<(i64, usize), DwarfError> {
    let _ = bytes;
    todo!("decode SLEB128 bytes with sign extension")
}

/// Encodes a signed 64-bit integer in SLEB128 format.
pub fn encode_sleb128(value: i64, out: &mut Vec<u8>) -> usize {
    let _ = (value, out);
    todo!("encode SLEB128 bytes")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineEntry {
    pub addr: u64,
    pub file: String,
    pub line: u32,
}

/// Finds the line entry with the greatest `addr <= target`. Assumes `table` is sorted by `addr`.
pub fn lookup_source(table: &[LineEntry], target: u64) -> Option<&LineEntry> {
    let _ = (table, target);
    todo!("binary search sorted line table")
}

/// Tracks patched INT3 (`0xCC`) software breakpoints inside a simulated code buffer.
#[derive(Default)]
pub struct BreakpointTable {
    // Internal map from address -> original opcode byte.
}

impl BreakpointTable {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, mem: &mut [u8], addr: usize) -> Result<u8, DwarfError> {
        let _ = (mem, addr);
        todo!("save original byte and write INT3 (0xCC)")
    }

    pub fn remove(&mut self, mem: &mut [u8], addr: usize) -> Result<u8, DwarfError> {
        let _ = (mem, addr);
        todo!("restore original byte at addr")
    }

    pub fn active_count(&self) -> usize {
        todo!("return number of active breakpoints")
    }
}
