#[test]
fn kmp_finds_overlapping_and_repeated_patterns() {
    assert_eq!(find_bytes(b"ababaabac", b"abac"), Some(5));
    assert_eq!(find_bytes(b"aaaaaab", b"aaab"), Some(3));
    assert_eq!(find_bytes(b"hello", b"xyz"), None);
    assert_eq!(find_bytes(b"abc", b""), Some(0));
    assert_eq!(find_bytes(b"ab", b"abc"), None);
}

#[test]
fn search_lines_case_sensitive_and_insensitive() {
    let text = "Alpha beta\nGamma RUST\nrustacean\n";
    let exact = search_lines(text, "RUST", false);
    assert_eq!(exact.len(), 1);
    assert_eq!(exact[0].line_no, 2);
    assert_eq!(exact[0].col_byte, 6);

    let fold = search_lines(text, "rust", true);
    assert_eq!(fold.len(), 2);
    assert_eq!(fold[0].line_no, 2);
    assert_eq!(fold[1].line_no, 3);
}

#[test]
fn search_lines_handles_utf8_multibyte_chars() {
    let text = "café noir\n日本語 rust テスト\n";
    let res = search_lines(text, "rust", false);
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].line_no, 2);
    assert_eq!(&res[0].line[res[0].col_byte..res[0].col_byte + 4], "rust");
}

#[test]
fn empty_pattern_yields_no_matches() {
    assert!(search_lines("hello\nworld", "", false).is_empty());
}
