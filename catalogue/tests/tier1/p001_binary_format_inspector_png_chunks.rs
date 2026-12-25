fn make_chunk(chunk_type: [u8; 4], data: &[u8]) -> Vec<u8> {
    let mut buf = Vec::new();
    buf.extend_from_slice(&(data.len() as u32).to_be_bytes());
    buf.extend_from_slice(&chunk_type);
    buf.extend_from_slice(data);
    let c = crc32(&chunk_type, data);
    buf.extend_from_slice(&c.to_be_bytes());
    buf
}

#[test]
fn parses_valid_ihdr_and_iend_zero_copy() {
    let mut png = PNG_SIGNATURE.to_vec();
    let ihdr = [0, 0, 0, 1, 0, 0, 0, 1, 8, 6, 0, 0, 0];
    png.extend_from_slice(&make_chunk(*b"IHDR", &ihdr));
    png.extend_from_slice(&make_chunk(*b"IEND", &[]));

    let chunks = parse_png_chunks(&png, true).unwrap();
    assert_eq!(chunks.len(), 2);
    assert_eq!(chunks[0].type_str(), Some("IHDR"));
    assert_eq!(chunks[0].data, &ihdr);
    assert!(chunks[0].has_valid_crc());
    // Zero-copy check: payload pointer lies directly inside `png`.
    let base = png.as_ptr() as usize;
    let ptr = chunks[0].data.as_ptr() as usize;
    assert!(ptr >= base && ptr + ihdr.len() <= base + png.len());
    assert_eq!(chunks[1].type_str(), Some("IEND"));
    assert!(chunks[1].data.is_empty());
}

#[test]
fn rejects_bad_signature() {
    assert_eq!(parse_png_chunks(b"NOTAPNG!", true), Err(PngError::InvalidSignature));
    assert_eq!(parse_png_chunks(&PNG_SIGNATURE[..4], false), Err(PngError::InvalidSignature));
}

#[test]
fn detects_crc_mismatch_when_enabled() {
    let mut png = PNG_SIGNATURE.to_vec();
    png.extend_from_slice(&make_chunk(*b"tEXt", b"hi"));
    let last = png.len() - 1;
    png[last] ^= 0xFF;

    assert!(matches!(
        parse_png_chunks(&png, true),
        Err(PngError::CrcMismatch { chunk_type, .. }) if chunk_type == *b"tEXt"
    ));
    let unchecked = parse_png_chunks(&png, false).unwrap();
    assert_eq!(unchecked.len(), 1);
    assert!(!unchecked[0].has_valid_crc());
}

#[test]
fn detects_truncated_chunk() {
    let mut png = PNG_SIGNATURE.to_vec();
    png.extend_from_slice(&10u32.to_be_bytes());
    png.extend_from_slice(b"IDAT");
    png.extend_from_slice(b"short");
    assert_eq!(parse_png_chunks(&png, false), Err(PngError::UnexpectedEof));
}

#[test]
fn empty_chunk_stream_after_signature_is_ok() {
    let chunks = parse_png_chunks(&PNG_SIGNATURE, true).unwrap();
    assert!(chunks.is_empty());
}
