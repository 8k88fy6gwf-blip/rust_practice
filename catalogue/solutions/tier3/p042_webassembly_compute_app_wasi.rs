//! Project 42: WebAssembly Compute App & WASI Plugin Host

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

impl From<u8> for SectionKind {
    fn from(id: u8) -> Self {
        match id {
            0 => Self::Custom,
            1 => Self::Type,
            2 => Self::Import,
            3 => Self::Function,
            4 => Self::Table,
            5 => Self::Memory,
            6 => Self::Global,
            7 => Self::Export,
            8 => Self::Start,
            9 => Self::Element,
            10 => Self::Code,
            11 => Self::Data,
            12 => Self::DataCount,
            other => Self::Unknown(other),
        }
    }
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
    let mut result = 0_u32;
    let mut shift = 0_u32;
    for (i, &byte) in input.iter().enumerate() {
        let low = (byte & 0x7F) as u32;
        if shift == 28 && low > 0x0F {
            return Err(WasmError::Leb128Overflow);
        }
        result |= low << shift;
        if byte & 0x80 == 0 {
            return Ok((result, i + 1));
        }
        shift += 7;
        if shift >= 35 {
            return Err(WasmError::Leb128Overflow);
        }
    }
    Err(WasmError::Truncated)
}

/// Validates the 8-byte WASM header and parses all top-level sections.
pub fn parse_module_sections(bytes: &[u8]) -> Result<Vec<WasmSection<'_>>, WasmError> {
    if bytes.len() < 8 {
        return Err(WasmError::InvalidHeader);
    }
    if bytes[0..4] != WASM_MAGIC || u32::from_le_bytes(bytes[4..8].try_into().unwrap()) != WASM_VERSION {
        return Err(WasmError::InvalidHeader);
    }
    let mut pos = 8;
    let mut sections = Vec::new();
    while pos < bytes.len() {
        let kind = SectionKind::from(bytes[pos]);
        pos += 1;
        let (len, used) = decode_leb128_u32(&bytes[pos..])?;
        pos += used;
        let end = pos.checked_add(len as usize).ok_or(WasmError::Truncated)?;
        if end > bytes.len() {
            return Err(WasmError::Truncated);
        }
        sections.push(WasmSection {
            kind,
            payload: &bytes[pos..end],
        });
        pos = end;
    }
    Ok(sections)
}

/// Fuel budget tracker for sandboxed plugin execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FuelMeter {
    remaining: u64,
}

impl FuelMeter {
    pub fn new(limit: u64) -> Self {
        Self { remaining: limit }
    }

    pub fn consume(&mut self, cost: u64) -> bool {
        if let Some(left) = self.remaining.checked_sub(cost) {
            self.remaining = left;
            true
        } else {
            self.remaining = 0;
            false
        }
    }

    pub fn remaining(&self) -> u64 {
        self.remaining
    }
}
