#[test]
fn round_trips_repetitive_data_and_compresses() {
    let data = b"ABCDABCDABCDABCDABCDABCDABCDABCD";
    let tokens = lz77_compress(data, 64);
    assert!(tokens.len() < data.len());
    let decoded = lz77_decompress(&tokens).unwrap();
    assert_eq!(decoded, data);
}

#[test]
fn handles_empty_and_incompressible_inputs() {
    assert!(lz77_compress(b"", 32).is_empty());
    assert_eq!(lz77_decompress(&[]).unwrap(), Vec::<u8>::new());

    let unique: Vec<u8> = (0u8..=40).collect();
    let tokens = lz77_compress(&unique, 32);
    assert_eq!(lz77_decompress(&tokens).unwrap(), unique);
}

#[test]
fn supports_overlapping_rle_match() {
    let tokens = [
        LzToken::Literal(b'A'),
        LzToken::Match { dist: 1, len: 10 },
    ];
    assert_eq!(lz77_decompress(&tokens).unwrap(), vec![b'A'; 11]);
}

#[test]
fn rejects_invalid_back_reference() {
    assert!(lz77_decompress(&[LzToken::Match { dist: 0, len: 3 }]).is_err());
    assert!(lz77_decompress(&[LzToken::Literal(1), LzToken::Match { dist: 2, len: 3 }]).is_err());
}

#[test]
fn round_trips_pseudo_random_bytes() {
    let mut seed: u32 = 0x1234_5678;
    let mut data = Vec::with_capacity(300);
    for _ in 0..300 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        data.push(((seed >> 24) & 0x0F) as u8);
    }
    let tokens = lz77_compress(&data, 64);
    assert_eq!(lz77_decompress(&tokens).unwrap(), data);
}
