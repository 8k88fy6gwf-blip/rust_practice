#[test]
fn rfc9000_varint_test_vectors() {
    let cases: &[(u64, &[u8])] = &[
        (37, &[0x25]),
        (15_293, &[0x7b, 0xbd]),
        (494_878_333, &[0x9d, 0x7f, 0x3e, 0x7d]),
        (151_288_809_941_952_652, &[0xc2, 0x19, 0x7c, 0x5e, 0xff, 0x14, 0xe8, 0x8c]),
    ];
    for &(val, expected) in cases {
        let mut buf = Vec::new();
        let n = encode_varint(val, &mut buf).unwrap();
        assert_eq!(n, expected.len());
        assert_eq!(buf, expected);
        assert_eq!(decode_varint(&buf), Ok((val, expected.len())));
    }
}

#[test]
fn varint_boundaries_and_errors() {
    for val in [0, 63, 64, 16_383, 16_384, (1 << 30) - 1, 1 << 30, VARINT_MAX] {
        let mut buf = Vec::new();
        let n = encode_varint(val, &mut buf).unwrap();
        assert_eq!(n, varint_len(val).unwrap());
        assert_eq!(decode_varint(&buf), Ok((val, n)));
    }
    assert_eq!(varint_len(VARINT_MAX + 1), Err(QuicError::VarintOverflow(VARINT_MAX + 1)));
    assert_eq!(decode_varint(&[]), Err(QuicError::UnexpectedEof));
    assert_eq!(decode_varint(&[0x40]), Err(QuicError::UnexpectedEof));
}

#[test]
fn stream_frame_roundtrip() {
    let frame = StreamFrame {
        stream_id: 4,
        offset: 1024,
        data: b"GET / HTTP/3".to_vec(),
        fin: true,
    };
    let encoded = frame.encode().unwrap();
    let (decoded, used) = StreamFrame::decode(&encoded).unwrap();
    assert_eq!(used, encoded.len());
    assert_eq!(decoded, frame);
}

#[test]
fn stream_assembler_out_of_order_and_overlap() {
    let mut asm = StreamAssembler::new();
    asm.push(6, b"world!", true);
    assert!(asm.read_contiguous().is_empty());
    assert!(!asm.is_finished());

    asm.push(0, b"hello ", false);
    asm.push(3, b"lo wo", false); // duplicate overlap
    assert_eq!(asm.read_contiguous(), b"hello world!".to_vec());
    assert!(asm.is_finished());
}
