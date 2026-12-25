#[test]
fn counts_utf8_chars_vs_bytes() {
    let text = "café\nrustacean!\n";
    let stats = compute_stats(text);
    assert_eq!(stats.lines, 2);
    assert_eq!(stats.words, 2);
    assert_eq!(stats.chars, 16);
    assert_eq!(stats.bytes, 17);
}

#[test]
fn empty_input_stats() {
    assert_eq!(compute_stats(""), TextStats::default());
    assert!(top_words("", 5).is_empty());
}

#[test]
fn top_words_normalizes_and_breaks_ties() {
    let text = "Rust, rust! Go? alpha beta Alpha. --";
    let top = top_words(text, 3);
    assert_eq!(
        top,
        vec![
            ("alpha".to_string(), 2),
            ("rust".to_string(), 2),
            ("beta".to_string(), 1),
        ]
    );
    assert!(top_words(text, 0).is_empty());
}

#[test]
fn merges_multiple_files() {
    let total = merge_stats(&[compute_stats("a b\n"), compute_stats("c\nd e\n")]);
    assert_eq!(total.lines, 3);
    assert_eq!(total.words, 5);
}
