#[test]
fn round_trip_all_bytes_and_no_homopolymers() {
    let data: Vec<u8> = (0u8..=255).collect();
    let dna = encode_dna(&data);
    assert_eq!(dna.len(), 256 * 6);
    assert_eq!(max_homopolymer(&dna), 1);
    assert_eq!(decode_dna(&dna).unwrap(), data);
}

#[test]
fn repeated_zeros_stay_gc_balanced_and_run_free() {
    let zeros = [0u8; 8];
    let dna = encode_dna(&zeros);
    assert_eq!(max_homopolymer(&dna), 1);
    let gc = gc_fraction(&dna);
    assert!((gc - 0.5).abs() < 1e-9);
    assert_eq!(decode_dna(&dna).unwrap(), zeros);
}

#[test]
fn consensus_recovers_from_substitution_errors() {
    let clean = encode_dna(b"AC");
    let mut r1 = clean.clone().into_bytes();
    let mut r2 = clean.clone().into_bytes();
    r1[0] = if r1[0] == b'A' { b'T' } else { b'A' };
    r2[7] = if r2[7] == b'C' { b'G' } else { b'C' };
    let s1 = std::str::from_utf8(&r1).unwrap();
    let s2 = std::str::from_utf8(&r2).unwrap();
    let recovered = consensus_strand(&[&clean, s1, s2]).unwrap();
    assert_eq!(recovered, clean);
    assert_eq!(decode_dna(&recovered).unwrap(), b"AC");
}
