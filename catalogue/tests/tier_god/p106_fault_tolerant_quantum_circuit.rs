#[test]
fn single_adjacent_pair_decodes_to_one_edge() {
    let dec = SurfaceCodeDecoder::new(5, 5);
    let syndromes = vec![(2, 1), (2, 2)];
    let flips = dec.decode(&syndromes);
    assert_eq!(flips.len(), 1);
    assert!(residual_syndromes(&syndromes, &flips).is_empty());
}

#[test]
fn distant_pair_decodes_with_manhattan_length() {
    let dec = SurfaceCodeDecoder::new(6, 6);
    let syndromes = vec![(0, 0), (3, 2)];
    let flips = dec.decode(&syndromes);
    assert!(residual_syndromes(&syndromes, &flips).is_empty());
    assert!(flips.len() >= 5);
}

#[test]
fn multiple_defect_pairs_all_cancel() {
    let dec = SurfaceCodeDecoder::new(7, 7);
    let syndromes = vec![(0, 1), (1, 1), (4, 3), (5, 5), (2, 5), (2, 6)];
    let flips = dec.decode(&syndromes);
    assert!(residual_syndromes(&syndromes, &flips).is_empty());
}
