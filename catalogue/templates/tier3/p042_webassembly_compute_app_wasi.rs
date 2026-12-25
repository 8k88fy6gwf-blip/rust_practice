//! Project 42: WebAssembly Compute App & WASI Plugin Host
//!
//! Parse WebAssembly binary module headers and section headers (LEB128-encoded),
//! and enforce execution budgets with a simple fuel meter.

pub const WASM_MAGIC: [u8; 4] = *b"\0asm";
pub const WASM_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Custom,
    Type,
    Import,
    Function,
    Table,
    Memory,
    Global,
    Export,
    Start,
    Element,
    Code,
    Data,
    DataCount,
    Unknown(u8),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmSection<'a> {
    pub kind: SectionKind,
    pub payload: &'a [u8],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmError {
    InvalidHeader,
    Truncated,
    Leb128Overflow,
}

/// Decodes an unsigned LEB128 `u32`, returning `(value, bytes_consumed)`.
pub fn decode_leb128_u32(input: &[u8]) -> Result<(u32, usize), WasmError> {
    let _ = input;
    todo!("decode unsigned LEB128 u32")
}

/// Validates the 8-byte WASM header and parses all top-level sections.
pub fn parse_module_sections(bytes: &[u8]) -> Result<Vec<WasmSection<'_>>, WasmError> {
    let _ = bytes;
    todo!("validate magic+version and iterate sections")
}

/// Fuel budget tracker for sandboxed plugin execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuelMeter {
    remaining: u64,
}

impl FuelMeter {
    pub fn new(limit: u64) -> Self {
        let _ = limit;
        todo!("initialize FuelMeter")
    }

    /// Consumes `cost` units of fuel. Returns `false` and saturates to 0 if insufficient.
    pub fn consume(&mut self, cost: u64) -> bool {
        let _ = cost;
        todo!("deduct fuel if available")
    }

    pub fn remaining(&self) -> u64 {
        todo!("return remaining fuel")
    }
}
