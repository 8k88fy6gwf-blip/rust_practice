#[test]
fn classic_he_she_his_hers_overlapping() {
    let ac = AhoCorasick::build(&["he", "she", "his", "hers"]);
    let text = b"ahishers";
    let mut found: Vec<(usize, usize, usize)> = ac
        .find_all(text)
        .into_iter()
        .map(|m| (m.pattern_id, m.start, m.end))
        .collect();
    found.sort();
    assert_eq!(found, vec![(0, 4, 6), (1, 3, 6), (2, 1, 4), (3, 4, 8)]);
}

#[test]
fn overlapping_self_similar_patterns() {
    let ac = AhoCorasick::build(&["a", "aa", "aaa"]);
    let matches = ac.find_all(b"aaa");
    assert_eq!(matches.len(), 6); // 3x "a", 2x "aa", 1x "aaa"
}

#[test]
fn empty_patterns_and_no_matches() {
    let ac = AhoCorasick::build(&["", "xyz"]);
    assert!(ac.find_all(b"abcdef").is_empty());
    let hits = ac.find_all(b"__xyz__");
    assert_eq!(hits, vec![Match { pattern_id: 1, start: 2, end: 5 }]);
}
