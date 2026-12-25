#[test]
fn encode_and_decompress_plain_name() {
    let wire = encode_name("api.example.com").unwrap();
    assert_eq!(wire, b"\x03api\x07example\x03com\x00");
    let (name, next) = decompress_name(&wire, 0).unwrap();
    assert_eq!(name, "api.example.com");
    assert_eq!(next, wire.len());
}

#[test]
fn decompresses_compression_pointer_and_returns_original_next_offset() {
    // offset 0: \x07example\x03com\x00 (13 bytes)
    // offset 13: \x03www\xC0\x00 (6 bytes)
    let mut pkt = encode_name("example.com").unwrap();
    let second_start = pkt.len();
    pkt.extend_from_slice(b"\x03www\xC0\x00");
    let (name, next) = decompress_name(&pkt, second_start).unwrap();
    assert_eq!(name, "www.example.com");
    assert_eq!(next, pkt.len());
}

#[test]
fn rejects_pointer_cycles_and_label_overflow() {
    // Self-referential pointer at offset 0 -> 0
    let cycle = [0xC0, 0x00];
    assert_eq!(decompress_name(&cycle, 0), Err(DnsError::PointerCycle));

    // Mutual cycle: 0 -> 2, 2 -> 0
    let mutual = [0xC0, 0x02, 0xC0, 0x00];
    assert_eq!(decompress_name(&mutual, 0), Err(DnsError::PointerCycle));

    let too_long = format!("{}.com", "a".repeat(64));
    assert_eq!(encode_name(&too_long), Err(DnsError::LabelTooLong));
}
