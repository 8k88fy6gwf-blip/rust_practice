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
    let mut globals: BTreeMap<String, u64> = BTreeMap::new();
    let mut locals: Vec<BTreeMap<String, u64>> = Vec::with_capacity(objects.len());
    let mut addrs: Vec<u64> = Vec::with_capacity(objects.len());

    let mut cursor = base_addr;
    for obj in objects {
        addrs.push(cursor);
        let mut local_map = BTreeMap::new();
        for sym in &obj.symbols {
            if !sym.is_defined {
                continue;
            }
            let addr = cursor + sym.offset as u64;
            if sym.is_global {
                if globals.contains_key(&sym.name) {
                    return Err(LinkError::DuplicateSymbol(sym.name.clone()));
                }
                globals.insert(sym.name.clone(), addr);
            } else {
                local_map.insert(sym.name.clone(), addr);
            }
        }
        locals.push(local_map);
        cursor += obj.code.len() as u64;
    }

    let mut sections = Vec::with_capacity(objects.len());
    for (i, obj) in objects.iter().enumerate() {
        let sec_addr = addrs[i];
        let mut bytes = obj.code.clone();
        for reloc in &obj.relocs {
            if reloc.offset.checked_add(4).map_or(true, |end| end > bytes.len()) {
                return Err(LinkError::OutOfBoundsReloc {
                    object: obj.name.clone(),
                    offset: reloc.offset,
                });
            }
            let sym_addr = locals[i]
                .get(&reloc.symbol)
                .or_else(|| globals.get(&reloc.symbol))
                .copied()
                .ok_or_else(|| LinkError::UndefinedSymbol(reloc.symbol.clone()))?;
            let p = (sec_addr + reloc.offset as u64) as i64;
            let s = sym_addr as i64;

            let patch = match reloc.kind {
                RelocKind::Abs32 => {
                    let val = s.checked_add(reloc.addend).ok_or_else(|| LinkError::RelocOverflow {
                        symbol: reloc.symbol.clone(),
                    })?;
                    let v = u32::try_from(val).map_err(|_| LinkError::RelocOverflow {
                        symbol: reloc.symbol.clone(),
                    })?;
                    v.to_le_bytes()
                }
                RelocKind::PcRel32 => {
                    let val = s
                        .checked_add(reloc.addend)
                        .and_then(|x| x.checked_sub(p))
                        .ok_or_else(|| LinkError::RelocOverflow {
                            symbol: reloc.symbol.clone(),
                        })?;
                    let v = i32::try_from(val).map_err(|_| LinkError::RelocOverflow {
                        symbol: reloc.symbol.clone(),
                    })?;
                    v.to_le_bytes()
                }
            };
            bytes[reloc.offset..reloc.offset + 4].copy_from_slice(&patch);
        }
        sections.push((obj.name.clone(), sec_addr, bytes));
    }

    Ok(LinkedImage { sections, globals })
}
