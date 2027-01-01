use super::*;

fn synthetic_elf() -> Vec<u8> {
    let mut b = vec![0u8; 256];
    b[0..4].copy_from_slice(b"\x7fELF");
    b[4] = 2; b[5] = 1; b[6] = 1;
    b[16..18].copy_from_slice(&2u16.to_le_bytes());   // ET_EXEC
    b[18..20].copy_from_slice(&62u16.to_le_bytes());  // x86-64
    b[24..32].copy_from_slice(&0x401000u64.to_le_bytes());
    b[32..40].copy_from_slice(&64u64.to_le_bytes());
    b[40..48].copy_from_slice(&120u64.to_le_bytes());
    b[54..56].copy_from_slice(&56u16.to_le_bytes());
    b[56..58].copy_from_slice(&1u16.to_le_bytes());
    b[58..60].copy_from_slice(&64u16.to_le_bytes());
    b[60..62].copy_from_slice(&1u16.to_le_bytes());
    let ph = 64;
    b[ph..ph + 4].copy_from_slice(&1u32.to_le_bytes());
    b[ph + 4..ph + 8].copy_from_slice(&5u32.to_le_bytes());
    b[ph + 16..ph + 24].copy_from_slice(&0x401000u64.to_le_bytes());
    b[ph + 32..ph + 40].copy_from_slice(&16u64.to_le_bytes());
    b[ph + 40..ph + 48].copy_from_slice(&16u64.to_le_bytes());
    let sh = 120;
    b[sh + 4..sh + 8].copy_from_slice(&1u32.to_le_bytes());
    b[sh + 24..sh + 32].copy_from_slice(&0x100u64.to_le_bytes());
    b[sh + 32..sh + 40].copy_from_slice(&16u64.to_le_bytes());
    b
}

#[test]
fn parses_elf64_headers_and_rejects_bad_input() {
    let elf = parse_elf64(&synthetic_elf()).unwrap();
    assert_eq!(elf.header.e_machine, 62);
    assert_eq!(elf.header.e_entry, 0x401000);
    assert_eq!(elf.segments.len(), 1);
    assert_eq!(elf.segments[0].p_flags, 5);
    assert_eq!(elf.sections.len(), 1);
    assert_eq!(elf.sections[0].sh_offset, 0x100);
    assert!(parse_elf64(b"not elf").is_err());
    let mut bad = synthetic_elf(); bad[4] = 1;
    assert!(parse_elf64(&bad).is_err());
    let mut trunc = synthetic_elf(); trunc.truncate(140);
    assert!(parse_elf64(&trunc).is_err());
}

#[test]
fn links_objects_and_applies_relocations() {
    let a = ObjectFile { bytes: vec![0; 16], symbols: [("data".to_string(), 8u64)].into_iter().collect(), relocations: vec![] };
    let b = ObjectFile {
        bytes: vec![0; 16],
        symbols: [("main".to_string(), 0u64)].into_iter().collect(),
        relocations: vec![
            Relocation { offset: 0, symbol: "data".into(), kind: RelocKind::Abs64, addend: 0 },
            Relocation { offset: 8, symbol: "data".into(), kind: RelocKind::PcRel32, addend: 0 },
        ],
    };
    let image = link_objects(&[a, b], 0x1000).unwrap();
    assert_eq!(image.symbols["data"], 0x1008);
    assert_eq!(image.symbols["main"], 0x1010);
    assert_eq!(image.relocations_applied, 2);
    let abs = u64::from_le_bytes(image.bytes[16..24].try_into().unwrap());
    assert_eq!(abs, 0x1008);
    let rel = i32::from_le_bytes(image.bytes[24..28].try_into().unwrap());
    assert_eq!(rel, 0x1008i64.wrapping_sub(0x1018 + 4) as i32);
}

#[test]
fn linker_rejects_duplicates_and_undefined_symbols() {
    let a = ObjectFile { bytes: vec![0; 8], symbols: [("x".into(), 0)].into_iter().collect(), relocations: vec![] };
    let b = ObjectFile { bytes: vec![0; 8], symbols: [("x".into(), 0)].into_iter().collect(), relocations: vec![] };
    assert!(link_objects(&[a, b], 0).is_err());
    let c = ObjectFile { bytes: vec![0; 8], symbols: HashMap::new(),
        relocations: vec![Relocation { offset: 0, symbol: "missing".into(), kind: RelocKind::Abs64, addend: 0 }] };
    assert!(link_objects(&[c], 0).is_err());
    let d = ObjectFile { bytes: vec![0; 4], symbols: [("x".into(), 0)].into_iter().collect(),
        relocations: vec![Relocation { offset: 0, symbol: "x".into(), kind: RelocKind::Abs64, addend: 0 }] };
    assert!(link_objects(&[d], 0).is_err());
}
