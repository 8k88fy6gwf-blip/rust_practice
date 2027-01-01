//! Starter for an ELF64 parser and static relocation linker.
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elf64Header { pub e_type: u16, pub e_machine: u16, pub e_entry: u64, pub e_phoff: u64, pub e_shoff: u64, pub e_phentsize: u16, pub e_phnum: u16, pub e_shentsize: u16, pub e_shnum: u16 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProgramHeader { pub p_type: u32, pub p_flags: u32, pub p_offset: u64, pub p_vaddr: u64, pub p_filesz: u64, pub p_memsz: u64, pub p_align: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SectionHeader { pub sh_type: u32, pub sh_flags: u64, pub sh_addr: u64, pub sh_offset: u64, pub sh_size: u64, pub sh_link: u32, pub sh_info: u32, pub sh_addralign: u64, pub sh_entsize: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elf64File { pub header: Elf64Header, pub segments: Vec<ProgramHeader>, pub sections: Vec<SectionHeader> }
pub fn parse_elf64(bytes: &[u8]) -> Result<Elf64File, String> { todo!() }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelocKind { Abs64, PcRel32 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relocation { pub offset: usize, pub symbol: String, pub kind: RelocKind, pub addend: i64 }
#[derive(Debug, Clone, Default)]
pub struct ObjectFile { pub bytes: Vec<u8>, pub symbols: HashMap<String, u64>, pub relocations: Vec<Relocation> }
#[derive(Debug, Clone, Default)]
pub struct LinkedImage { pub base: u64, pub bytes: Vec<u8>, pub symbols: HashMap<String, u64>, pub relocations_applied: usize }
pub fn link_objects(objects: &[ObjectFile], base: u64) -> Result<LinkedImage, String> { todo!() }
