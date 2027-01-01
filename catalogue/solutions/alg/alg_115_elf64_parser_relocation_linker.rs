//! ELF64 header/program/section parser and a minimal static relocation linker.

use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elf64Header {
    pub e_type: u16, pub e_machine: u16, pub e_entry: u64,
    pub e_phoff: u64, pub e_shoff: u64, pub e_phentsize: u16,
    pub e_phnum: u16, pub e_shentsize: u16, pub e_shnum: u16,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramHeader {
    pub p_type: u32, pub p_flags: u32, pub p_offset: u64, pub p_vaddr: u64,
    pub p_filesz: u64, pub p_memsz: u64, pub p_align: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionHeader {
    pub sh_type: u32, pub sh_flags: u64, pub sh_addr: u64, pub sh_offset: u64,
    pub sh_size: u64, pub sh_link: u32, pub sh_info: u32, pub sh_addralign: u64, pub sh_entsize: u64,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elf64File { pub header: Elf64Header, pub segments: Vec<ProgramHeader>, pub sections: Vec<SectionHeader> }

fn need(bytes: &[u8], off: usize, len: usize) -> Result<(), String> {
    if off.checked_add(len).map_or(true, |end| end > bytes.len()) { Err(format!("truncated at offset {off}")) } else { Ok(()) }
}
fn u16_at(b: &[u8], o: usize) -> Result<u16, String> { need(b, o, 2)?; Ok(u16::from_le_bytes([b[o], b[o+1]])) }
fn u32_at(b: &[u8], o: usize) -> Result<u32, String> { need(b, o, 4)?; Ok(u32::from_le_bytes([b[o], b[o+1], b[o+2], b[o+3]])) }
fn u64_at(b: &[u8], o: usize) -> Result<u64, String> {
    need(b, o, 8)?;
    Ok(u64::from_le_bytes([b[o],b[o+1],b[o+2],b[o+3],b[o+4],b[o+5],b[o+6],b[o+7]]))
}

pub fn parse_elf64(bytes: &[u8]) -> Result<Elf64File, String> {
    if bytes.len() < 64 { return Err("file shorter than ELF64 header".into()); }
    if &bytes[0..4] != b"\x7fELF" { return Err("bad ELF magic".into()); }
    if bytes[4] != 2 { return Err("not ELF64".into()); }
    if bytes[5] != 1 { return Err("not little-endian ELF".into()); }
    let header = Elf64Header {
        e_type: u16_at(bytes, 16)?,
        e_machine: u16_at(bytes, 18)?,
        e_entry: u64_at(bytes, 24)?,
        e_phoff: u64_at(bytes, 32)?,
        e_shoff: u64_at(bytes, 40)?,
        e_phentsize: u16_at(bytes, 54)?,
        e_phnum: u16_at(bytes, 56)?,
        e_shentsize: u16_at(bytes, 58)?,
        e_shnum: u16_at(bytes, 60)?,
    };
    let mut segments = Vec::new();
    if header.e_phnum > 0 {
        if header.e_phentsize < 56 { return Err("program header entry too small".into()); }
        for i in 0..header.e_phnum as usize {
            let base = header.e_phoff as usize + i * header.e_phentsize as usize;
            need(bytes, base, 56)?;
            segments.push(ProgramHeader {
                p_type: u32_at(bytes, base)?, p_flags: u32_at(bytes, base + 4)?,
                p_offset: u64_at(bytes, base + 8)?, p_vaddr: u64_at(bytes, base + 16)?,
                p_filesz: u64_at(bytes, base + 32)?, p_memsz: u64_at(bytes, base + 40)?,
                p_align: u64_at(bytes, base + 48)?,
            });
        }
    }
    let mut sections = Vec::new();
    if header.e_shnum > 0 {
        if header.e_shentsize < 64 { return Err("section header entry too small".into()); }
        for i in 0..header.e_shnum as usize {
            let base = header.e_shoff as usize + i * header.e_shentsize as usize;
            need(bytes, base, 64)?;
            sections.push(SectionHeader {
                sh_type: u32_at(bytes, base + 4)?, sh_flags: u64_at(bytes, base + 8)?,
                sh_addr: u64_at(bytes, base + 16)?, sh_offset: u64_at(bytes, base + 24)?,
                sh_size: u64_at(bytes, base + 32)?, sh_link: u32_at(bytes, base + 40)?,
                sh_info: u32_at(bytes, base + 44)?, sh_addralign: u64_at(bytes, base + 48)?,
                sh_entsize: u64_at(bytes, base + 56)?,
            });
        }
    }
    Ok(Elf64File { header, segments, sections })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelocKind { Abs64, PcRel32 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation { pub offset: usize, pub symbol: String, pub kind: RelocKind, pub addend: i64 }
#[derive(Debug, Clone, Default)]
pub struct ObjectFile {
    pub bytes: Vec<u8>,
    pub symbols: HashMap<String, u64>,
    pub relocations: Vec<Relocation>,
}
#[derive(Debug, Clone, Default)]
pub struct LinkedImage {
    pub base: u64,
    pub bytes: Vec<u8>,
    pub symbols: HashMap<String, u64>,
    pub relocations_applied: usize,
}

pub fn link_objects(objects: &[ObjectFile], base: u64) -> Result<LinkedImage, String> {
    let mut image = LinkedImage { base, ..Default::default() };
    let mut object_bases = Vec::with_capacity(objects.len());
    let mut cursor = base;
    for obj in objects {
        let align = 16u64;
        cursor = (cursor + align - 1) & !(align - 1);
        object_bases.push(cursor);
        for (name, offset) in &obj.symbols {
            let addr = cursor.checked_add(*offset).ok_or("symbol address overflow")?;
            if image.symbols.insert(name.clone(), addr).is_some() {
                return Err(format!("duplicate symbol {name}"));
            }
        }
        image.bytes.extend_from_slice(&obj.bytes);
        // Pad to next 16-byte boundary for the next object.
        let used = image.bytes.len();
        let target_len = object_bases.len() * 0; // keep simple padding below
        let _ = (used, target_len);
        let rem = (image.bytes.len() as u64) % align;
        if rem != 0 && !std::ptr::eq(obj, objects.last().unwrap()) {
            image.bytes.extend(std::iter::repeat(0u8).take((align - rem) as usize));
        }
        cursor = base + image.bytes.len() as u64;
    }
    // Recompute object bases deterministically with explicit padding (above loop base variable).
    image.bytes.clear();
    image.symbols.clear();
    object_bases.clear();
    let mut cur = base;
    let mut layout = Vec::new();
    for obj in objects {
        cur = (cur + 15) & !15;
        layout.push((cur, obj.bytes.len()));
        for (name, offset) in &obj.symbols {
            image.symbols.insert(name.clone(), cur + offset);
        }
        cur += obj.bytes.len() as u64;
    }
    let total = cur - base;
    image.bytes = vec![0u8; total as usize];
    for (i, obj) in objects.iter().enumerate() {
        let (start, len) = layout[i];
        let off = (start - base) as usize;
        image.bytes[off..off + len].copy_from_slice(&obj.bytes);
    }
    for (i, obj) in objects.iter().enumerate() {
        let (start, len) = layout[i];
        for rel in &obj.relocations {
            let target = *image.symbols.get(&rel.symbol).ok_or_else(|| format!("undefined symbol {}", rel.symbol))?;
            let place = start.checked_add(rel.offset as u64).ok_or("relocation overflow")?;
            let off = (place - base) as usize;
            match rel.kind {
                RelocKind::Abs64 => {
                    if rel.offset + 8 > len { return Err("Abs64 relocation out of bounds".into()); }
                    let value = (target as i128 + rel.addend as i128) as u64;
                    image.bytes[off..off + 8].copy_from_slice(&value.to_le_bytes());
                }
                RelocKind::PcRel32 => {
                    if rel.offset + 4 > len { return Err("PcRel32 relocation out of bounds".into()); }
                    let delta = target as i128 + rel.addend as i128 - (place as i128 + 4);
                    if delta < i32::MIN as i128 || delta > i32::MAX as i128 { return Err("PcRel32 overflow".into()); }
                    image.bytes[off..off + 4].copy_from_slice(&(delta as i32).to_le_bytes());
                }
            }
            image.relocations_applied += 1;
        }
    }
    Ok(image)
}
