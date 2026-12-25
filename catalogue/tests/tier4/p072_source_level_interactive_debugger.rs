#[test]
fn uleb128_spec_vectors_and_boundaries() {
    let cases: &[(u64, &[u8])] = &[
        (0, &[0x00]),
        (2, &[0x02]),
        (127, &[0x7F]),
        (128, &[0x80, 0x01]),
        (129, &[0x81, 0x01]),
        (12857, &[0xB9, 0x64]),
        (624_485, &[0xE5, 0x8E, 0x26]),
    ];
    for &(val, expected) in cases {
        let mut buf = Vec::new();
        assert_eq!(encode_uleb128(val, &mut buf), expected.len());
        assert_eq!(buf, expected);
        assert_eq!(decode_uleb128(&buf), Ok((val, expected.len())));
    }
    let mut max_buf = Vec::new();
    encode_uleb128(u64::MAX, &mut max_buf);
    assert_eq!(decode_uleb128(&max_buf), Ok((u64::MAX, 10)));
}

#[test]
fn sleb128_spec_vectors_and_errors() {
    for val in [0i64, 2, -2, 127, -127, 128, -128, -123456, i64::MIN, i64::MAX] {
        let mut buf = Vec::new();
        let n = encode_sleb128(val, &mut buf);
        assert_eq!(decode_sleb128(&buf), Ok((val, n)));
    }
    assert_eq!(decode_uleb128(&[0x80]), Err(DwarfError::Truncated));
    assert_eq!(decode_sleb128(&[0x80]), Err(DwarfError::Truncated));
    assert_eq!(decode_uleb128(&[0x80; 11]), Err(DwarfError::Overflow));
}

#[test]
fn line_table_lookup() {
    let table = vec![
        LineEntry { addr: 0x1000, file: "main.rs".into(), line: 10 },
        LineEntry { addr: 0x1010, file: "main.rs".into(), line: 12 },
        LineEntry { addr: 0x1028, file: "util.rs".into(), line: 5 },
    ];
    assert_eq!(lookup_source(&table, 0x0FFF), None);
    assert_eq!(lookup_source(&table, 0x1000).unwrap().line, 10);
    assert_eq!(lookup_source(&table, 0x100C).unwrap().line, 10);
    assert_eq!(lookup_source(&table, 0x1010).unwrap().line, 12);
    assert_eq!(lookup_source(&table, 0x2000).unwrap().file, "util.rs");
}

#[test]
fn breakpoint_int3_patch_and_restore() {
    let mut mem = vec![0x55, 0x48, 0x89, 0xE5, 0xC3];
    let mut bp = BreakpointTable::new();
    assert_eq!(bp.set(&mut mem, 2), Ok(0x89));
    assert_eq!(mem[2], INT3);
    assert_eq!(bp.active_count(), 1);
    assert_eq!(bp.remove(&mut mem, 2), Ok(0x89));
    assert_eq!(mem[2], 0x89);
    assert_eq!(bp.active_count(), 0);
    assert_eq!(bp.set(&mut mem, 99), Err(DwarfError::OutOfBounds(99)));
}
