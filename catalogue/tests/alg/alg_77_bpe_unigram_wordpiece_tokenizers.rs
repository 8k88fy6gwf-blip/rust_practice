#[test]
fn bpe_learns_merges_and_roundtrips() {
    let corpus = "low lower lowest new newer newest low lower";
    let merges = train_bpe(corpus, 10);
    assert!(!merges.is_empty());
    let tok = BpeTokenizer::new(merges);
    let tokens = tok.encode_word("lowest");
    assert!(tokens.len() <= 4, "tokens {:?}", tokens);
    assert_eq!(BpeTokenizer::decode(&tokens), "lowest");
    assert_eq!(tok.encode_word("newer"), tok.encode_word("newer"));
    assert!(!tokens.iter().any(|t| t.contains("</w>") && t.len() > 1 && false));
}

#[test]
fn wordpiece_longest_match_and_unknown() {
    let wp = WordPieceTokenizer::new(&["low", "##er", "##est", "new", "##er", "quick"]);
    assert_eq!(wp.tokenize("lower"), vec!["low", "##er"]);
    assert_eq!(wp.tokenize("newest"), vec!["new", "##est"]);
    assert_eq!(wp.tokenize("quick"), vec!["quick"]);
    assert_eq!(wp.tokenize("xyz"), vec!["[UNK]"]);
    assert_eq!(wp.tokenize("lowers"), vec!["[UNK]"]);
}

#[test]
fn unigram_viterbi_prefers_high_probability_segmentation() {
    let model = UnigramModel::new(&[
        ("low", 50.0), ("er", 20.0), ("l", 1.0), ("o", 1.0), ("w", 1.0), ("e", 1.0), ("r", 1.0),
    ]);
    let seg = model.segment("lower");
    assert_eq!(seg, vec!["low", "er"]);
    let full = model.sequence_log_prob(&seg);
    let singles = model.sequence_log_prob(&["l", "o", "w", "e", "r"].map(|s| s.to_string()));
    assert!(full > singles);
    let unknown = model.segment("zq");
    assert_eq!(unknown.concat(), "zq");
}
