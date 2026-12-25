//! Project 73: Native ELF / Mach-O Linker
//!
//! Static object linker performing section layout, global/local symbol table
//! resolution, and `Abs32` / `PcRel32` little-endian relocation patching.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub name: String,
    pub offset: usize,
    pub is_global: bool,
    pub is_defined: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelocKind {
    /// Writes `(S + A) as u32` little-endian.
    Abs32,
    /// Writes `(S + A - P) as i32` little-endian.
    PcRel32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reloc {
    pub offset: usize,
    pub symbol: String,
    pub kind: RelocKind,
    pub addend: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectFile {
    pub name: String,
    pub code: Vec<u8>,
    pub symbols: Vec<Symbol>,
    pub relocs: Vec<Reloc>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkError {
    DuplicateSymbol(String),
    UndefinedSymbol(String),
    OutOfBoundsReloc { object: String, offset: usize },
    RelocOverflow { symbol: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedImage {
    pub sections: Vec<(String, u64, Vec<u8>)>,
    pub globals: BTreeMap<String, u64>,
}

/// Links object files contiguously starting at `base_addr`, resolving symbols
/// and patching `Abs32` and `PcRel32` relocations.
pub fn link(objects: &[ObjectFile], base_addr: u64) -> Result<LinkedImage, LinkError> {
    let _ = (objects, base_addr);
    todo!("lay out sections, build global table, apply relocations")
}
