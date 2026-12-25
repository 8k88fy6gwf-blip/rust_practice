#[test]
fn bwt_round_trip_recovers_dna_sequence() {
    let seq = "ACGTACGTAGCAT";
    let bwt = build_bwt(seq).unwrap();
    assert_eq!(bwt.len(), seq.len() + 1);
    assert_eq!(invert_bwt(&bwt).unwrap(), seq);
}

#[test]
fn fm_index_backward_search_counts_and_locates() {
    let idx = FmIndex::new("ACGACGTTACG").unwrap();
    assert_eq!(idx.count("ACG"), 3);
    assert_eq!(idx.locate("ACG"), vec![0, 3, 8]);
    assert_eq!(idx.locate("GTT"), vec![5]);
    assert_eq!(idx.count("CCCC"), 0);
}

#[test]
fn rejects_non_dna_alphabet() {
    assert!(build_bwt("ACGTX").is_err());
    assert!(FmIndex::new("AC$GT").is_err());
}
