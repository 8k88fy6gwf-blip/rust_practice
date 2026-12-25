#[test]
fn finds_exact_local_motif_inside_flanking_noise() {
    let aln = smith_waterman(b"TTTTACGTTACCCCC", b"GGGGACGTTAGGGG", Scoring::default());
    assert_eq!(aln.score, 12); // 6 matches * 2
    assert_eq!(aln.aligned_a, "ACGTTA");
    assert_eq!(aln.aligned_b, "ACGTTA");
    assert_eq!((aln.a_start, aln.a_end), (4, 10));
    assert_eq!((aln.b_start, aln.b_end), (4, 10));
}

#[test]
fn classic_gap_alignment_matches_expected_score() {
    let scoring = Scoring {
        match_score: 3,
        mismatch_penalty: -3,
        gap_penalty: -2,
    };
    let aln = smith_waterman(b"TGTTACGG", b"GGTTGACTA", scoring);
    assert_eq!(aln.score, 13);
    assert_eq!(aln.aligned_a, "GTT-AC");
    assert_eq!(aln.aligned_b, "GTTGAC");
}

#[test]
fn disjoint_sequences_return_zero_score() {
    let aln = smith_waterman(b"AAAA", b"CCCC", Scoring::default());
    assert_eq!(aln.score, 0);
    assert!(aln.aligned_a.is_empty());
    assert!(aln.aligned_b.is_empty());
}
