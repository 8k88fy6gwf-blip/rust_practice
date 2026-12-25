#[test]
fn leb128_decodes_single_and_multibyte_values() {
    assert_eq!(decode_leb128_u32(&[0x05]), Ok((5, 1)));
    assert_eq!(decode_leb128_u32(&[0xE5, 0x8E, 0x26]), Ok((624_485, 3)));
    assert_eq!(decode_leb128_u32(&[0x80]), Err(WasmError::Truncated));
    assert_eq!(
        decode_leb128_u32(&[0x80, 0x80, 0x80, 0x80, 0x10]),
        Err(WasmError::Leb128Overflow)
    );
}

#[test]
fn parses_valid_wasm_module_sections() {
    let mut mod_bytes = Vec::new();
    mod_bytes.extend_from_slice(&WASM_MAGIC);
    mod_bytes.extend_from_slice(&WASM_VERSION.to_le_bytes());
    // Type section (id=1), len=4
    mod_bytes.extend_from_slice(&[1, 4, 1, 0x60, 0, 0]);
    // Custom section (id=0), len=2
    mod_bytes.extend_from_slice(&[0, 2, b'h', b'i']);

    let sections = parse_module_sections(&mod_bytes).unwrap();
    assert_eq!(sections.len(), 2);
    assert_eq!(sections[0].kind, SectionKind::Type);
    assert_eq!(sections[0].payload, &[1, 0x60, 0, 0]);
    assert_eq!(sections[1].kind, SectionKind::Custom);
    assert_eq!(sections[1].payload, b"hi");
}

#[test]
fn rejects_bad_header_and_truncated_section() {
    assert_eq!(parse_module_sections(b"\0asm\x02\0\0\0"), Err(WasmError::InvalidHeader));
    assert_eq!(parse_module_sections(b"\0asm"), Err(WasmError::InvalidHeader));
    assert_eq!(
        parse_module_sections(b"\0asm\x01\0\0\0\x01\x05\x00"),
        Err(WasmError::Truncated)
    );
}

#[test]
fn fuel_meter_enforces_budget() {
    let mut meter = FuelMeter::new(100);
    assert!(meter.consume(40));
    assert_eq!(meter.remaining(), 60);
    assert!(!meter.consume(61));
    assert_eq!(meter.remaining(), 0);
}
