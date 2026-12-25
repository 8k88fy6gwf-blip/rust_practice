#[test]
fn frame_header_roundtrip_and_reserved_bit_mask() {
    let hdr = FrameHeader {
        length: 0x01_23_45,
        frame_type: FrameType::Headers,
        flags: 0x05,
        stream_id: 0x8000_0007, // reserved MSB set
    };
    let mut raw = encode_header(&hdr).unwrap();
    assert_eq!(raw.len(), 9);
    assert_eq!(raw[5] & 0x80, 0);
    // Simulate peer sending reserved bit set
    raw[5] |= 0x80;
    let decoded = decode_header(&raw).unwrap();
    assert_eq!(decoded.length, 0x01_23_45);
    assert_eq!(decoded.frame_type, FrameType::Headers);
    assert_eq!(decoded.flags, 0x05);
    assert_eq!(decoded.stream_id, 7);
}

#[test]
fn frame_header_validation_errors() {
    assert_eq!(decode_header(&[0u8; 8]), Err(FrameError::TooShort));
    let bad = FrameHeader {
        length: MAX_FRAME_PAYLOAD + 1,
        frame_type: FrameType::Data,
        flags: 0,
        stream_id: 1,
    };
    assert_eq!(encode_header(&bad), Err(FrameError::LengthOverflow(MAX_FRAME_PAYLOAD + 1)));
}

#[test]
fn flow_control_window_consume_and_replenish() {
    let mut win = FlowControlWindow::new(65_535);
    assert!(win.consume(60_000).is_ok());
    assert_eq!(win.available(), 5_535);
    assert_eq!(win.consume(6_000), Err(FrameError::WindowExhausted));
    assert!(win.replenish(1_000).is_ok());
    assert_eq!(win.available(), 6_535);
    assert_eq!(win.replenish(u32::MAX), Err(FrameError::WindowOverflow));
}
