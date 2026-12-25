#[test]
fn dct_and_idct_roundtrip_signal() {
    let signal = [10.0, 20.0, 35.0, 40.0, 30.0, 15.0, 5.0, -5.0];
    let coeffs = dct_1d_8(&signal);
    let recon = idct_1d_8(&coeffs);
    for (a, b) in signal.iter().zip(recon.iter()) {
        assert!((a - b).abs() < 1e-9, "expected {a}, got {b}");
    }
}

#[test]
fn dct_dc_component_matches_scaled_sum() {
    let constant = [4.0; 8];
    let coeffs = dct_1d_8(&constant);
    assert!((coeffs[0] - 4.0 * 8.0_f64.sqrt()).abs() < 1e-9);
    for &ac in &coeffs[1..] {
        assert!(ac.abs() < 1e-9);
    }
}

#[test]
fn parses_mp4_boxes_standard_and_eof() {
    let mut bytes = Vec::new();
    // ftyp box, size=12, payload=isom
    bytes.extend_from_slice(&12_u32.to_be_bytes());
    bytes.extend_from_slice(b"ftypisom");
    // mdat box, size=0 (extends to EOF), payload=abc
    bytes.extend_from_slice(&0_u32.to_be_bytes());
    bytes.extend_from_slice(b"mdatabc");

    let boxes = parse_mp4_boxes(&bytes).unwrap();
    assert_eq!(boxes.len(), 2);
    assert_eq!(boxes[0], Mp4Box { box_type: *b"ftyp", payload: b"isom" });
    assert_eq!(boxes[1], Mp4Box { box_type: *b"mdat", payload: b"abc" });
    assert!(parse_mp4_boxes(&[0, 0, 0, 20, b'f', b't', b'y', b'p']).is_err());
}
