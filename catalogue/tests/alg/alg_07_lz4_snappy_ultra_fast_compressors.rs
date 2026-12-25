#[test]
fn empty_and_short_inputs() {
    assert_eq!(lz4_decompress(&lz4_compress(&[]), 16).unwrap(), Vec::<u8>::new());
    for input in [&b"a"[..], &b"abc"[..], &b"abcd"[..], &b"hello"[..]] {
        let c = lz4_compress(input);
        assert_eq!(lz4_decompress(&c, 64).unwrap(), input);
    }
}

#[test]
fn repetitive_and_overlapping_matches_compress() {
    let run = vec![b'Z'; 500];
    let c = lz4_compress(&run);
    assert!(c.len() < 32, "expected strong RLE match compression, got {}", c.len());
    assert_eq!(lz4_decompress(&c, 1024).unwrap(), run);

    let pattern = b"ABCD1234EFGH".repeat(40);
    let c2 = lz4_compress(&pattern);
    assert!(c2.len() < pattern.len() / 4);
    assert_eq!(lz4_decompress(&c2, 1024).unwrap(), pattern);
}

#[test]
fn long_literal_run_round_trips() {
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    let data: Vec<u8> = (0..1200)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            (x & 0xFF) as u8
        })
        .collect();
    let c = lz4_compress(&data);
    assert_eq!(lz4_decompress(&c, 2000).unwrap(), data);
}

#[test]
fn detects_invalid_offset_and_truncation() {
    // 0 literals, offset = 0 (invalid)
    let bad_offset = [0x00u8, 0x00, 0x00];
    assert_eq!(lz4_decompress(&bad_offset, 64), Err(Lz4Error::InvalidOffset));

    // 10 literals promised, only 2 bytes supplied
    let truncated = [0xA0u8, b'a', b'b'];
    assert_eq!(lz4_decompress(&truncated, 64), Err(Lz4Error::Truncated));

    let valid = lz4_compress(&vec![b'x'; 200]);
    assert_eq!(lz4_decompress(&valid, 50), Err(Lz4Error::OutputOverflow));
}
