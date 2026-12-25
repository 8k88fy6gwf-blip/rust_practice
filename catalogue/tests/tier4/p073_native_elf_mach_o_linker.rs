#[test]
fn links_two_objects_with_pcrel32_and_abs32() {
    let a = ObjectFile {
        name: "a.o".into(),
        code: vec![0xE8, 0, 0, 0, 0, 0xB8, 0, 0, 0, 0], // call helper; mov eax, helper+2
        symbols: vec![Symbol {
            name: "main".into(),
            offset: 0,
            is_global: true,
            is_defined: true,
        }],
        relocs: vec![
            Reloc { offset: 1, symbol: "helper".into(), kind: RelocKind::PcRel32, addend: -4 },
            Reloc { offset: 6, symbol: "helper".into(), kind: RelocKind::Abs32, addend: 2 },
        ],
    };
    let b = ObjectFile {
        name: "b.o".into(),
        code: vec![0x90, 0xC3],
        symbols: vec![Symbol {
            name: "helper".into(),
            offset: 0,
            is_global: true,
            is_defined: true,
        }],
        relocs: vec![],
    };

    let img = link(&[a, b], 0x1000).unwrap();
    assert_eq!(img.globals.get("main"), Some(&0x1000));
    assert_eq!(img.globals.get("helper"), Some(&0x100A));

    let a_bytes = &img.sections[0].2;
    let rel = i32::from_le_bytes(a_bytes[1..5].try_into().unwrap());
    assert_eq!(rel, 0x100A - 4 - 0x1001);
    let abs = u32::from_le_bytes(a_bytes[6..10].try_into().unwrap());
    assert_eq!(abs, 0x100C);
}

#[test]
fn local_symbols_do_not_collide() {
    let make = |name: &str| ObjectFile {
        name: name.into(),
        code: vec![0, 0, 0, 0, 0xC3],
        symbols: vec![Symbol {
            name: "helper".into(),
            offset: 4,
            is_global: false,
            is_defined: true,
        }],
        relocs: vec![Reloc { offset: 0, symbol: "helper".into(), kind: RelocKind::Abs32, addend: 0 }],
    };
    let img = link(&[make("o1.o"), make("o2.o")], 0x2000).unwrap();
    assert!(img.globals.is_empty());
    assert_eq!(u32::from_le_bytes(img.sections[0].2[0..4].try_into().unwrap()), 0x2004);
    assert_eq!(u32::from_le_bytes(img.sections[1].2[0..4].try_into().unwrap()), 0x2009);
}

#[test]
fn rejects_duplicate_and_undefined_symbols() {
    let dup = ObjectFile {
        name: "x.o".into(),
        code: vec![0xC3],
        symbols: vec![Symbol { name: "foo".into(), offset: 0, is_global: true, is_defined: true }],
        relocs: vec![],
    };
    assert_eq!(link(&[dup.clone(), dup], 0x1000), Err(LinkError::DuplicateSymbol("foo".into())));

    let undef = ObjectFile {
        name: "u.o".into(),
        code: vec![0, 0, 0, 0],
        symbols: vec![],
        relocs: vec![Reloc { offset: 0, symbol: "missing".into(), kind: RelocKind::Abs32, addend: 0 }],
    };
    assert_eq!(link(&[undef], 0x1000), Err(LinkError::UndefinedSymbol("missing".into())));
}
