#[test]
fn empty_and_single_symbol_round_trip() {
    let empty = rans_encode(&[]);
    assert_eq!(rans_decode(&empty).unwrap(), Vec::<u8>::new());

    let single = vec![b'A'; 500];
    let enc = rans_encode(&single);
    assert_eq!(rans_decode(&enc).unwrap(), single);
    // Highly skewed single symbol should emit far fewer bytes than input.
    assert!(enc.bytes.len() < 10);
}

#[test]
fn skewed_text_compresses_and_round_trips() {
    let input = b"the quick brown fox jumps over the lazy dog; \
                  aaaaaaaabbbbbbbbccccaaaabbbbaaaaccccaaabbb"
        .repeat(20);
    let enc = rans_encode(&input);
    let dec = rans_decode(&enc).unwrap();
    assert_eq!(dec, input);
    assert!(
        enc.bytes.len() < input.len(),
        "expected compression: {} vs {}",
        enc.bytes.len(),
        input.len()
    );
}

#[test]
fn all_256_byte_values_round_trip() {
    let mut data: Vec<u8> = (0..=255).collect();
    data.extend((0..=255).rev());
    data.extend(std::iter::repeat(0x42).take(100));
    let enc = rans_encode(&data);
    assert_eq!(rans_decode(&enc).unwrap(), data);
}

#[test]
fn rejects_invalid_frequency_table() {
    let bad = RansEncoded {
        freqs: vec![(b'a', 100)],
        state: 1 << 23,
        bytes: vec![],
        len: 1,
    };
    assert_eq!(rans_decode(&bad), Err(RansError::InvalidFrequencyTable));
}
