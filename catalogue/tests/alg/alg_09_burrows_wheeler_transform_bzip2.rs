#[test]
fn bwt_classic_banana_vector() {
    let (last, idx) = bwt_encode(b"banana");
    assert_eq!(last, b"nnbaaa");
    assert_eq!(idx, 3);
    assert_eq!(bwt_decode(&last, idx), b"banana");
}

#[test]
fn bwt_empty_and_uniform_blocks() {
    let (e, i) = bwt_encode(b"");
    assert!(e.is_empty() && i == 0);
    assert!(bwt_decode(&e, i).is_empty());

    let same = vec![b'q'; 32];
    let (l, p) = bwt_encode(&same);
    assert_eq!(l, same);
    assert_eq!(bwt_decode(&l, p), same);
}

#[test]
fn bwt_plus_mtf_full_pipeline_round_trip() {
    let input = b"SIX.MIXED.PIXIES.SIFT.SIXTY.PIXIE.DUST.BOXES";
    let (last, primary) = bwt_encode(input);
    let mtf = mtf_encode(&last);
    // Repeated characters after BWT produce zeros in MTF output.
    assert!(mtf.iter().filter(|&&b| b == 0).count() >= 4);

    let un_mtf = mtf_decode(&mtf);
    assert_eq!(un_mtf, last);
    let recovered = bwt_decode(&un_mtf, primary);
    assert_eq!(recovered, input);
}

#[test]
fn binary_data_with_nuls_round_trips() {
    let data: Vec<u8> = (0..100).map(|i| ((i * 37) % 256) as u8).collect();
    let (last, primary) = bwt_encode(&data);
    let recovered = bwt_decode(&mtf_decode(&mtf_encode(&last)), primary);
    assert_eq!(recovered, data);
}
