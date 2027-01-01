#[test]
fn kmp_and_rabin_karp_find_overlapping_matches() {
    let text = "ababababab";
    let pat = "aba";
    assert_eq!(kmp_search(text, pat), vec![0, 2, 4, 6]);
    assert_eq!(rabin_karp_search(text, pat), vec![0, 2, 4, 6]);
    assert_eq!(kmp_search("aaaaa", "aa"), vec![0, 1, 2, 3]);
    assert_eq!(rabin_karp_search("abc", "abcd"), Vec::<usize>::new());
}

#[test]
fn empty_pattern_and_prefix_function() {
    assert_eq!(kmp_prefix(b"ababaca"), vec![0, 0, 1, 2, 3, 0, 1]);
    assert_eq!(kmp_search("abc", ""), vec![0, 1, 2, 3]);
    assert_eq!(rabin_karp_search("abc", ""), vec![0, 1, 2, 3]);
}

#[test]
fn z_function_and_no_match_cases() {
    assert_eq!(z_function(b"aabcaabxaaaz"), vec![12, 1, 0, 0, 3, 1, 0, 0, 2, 2, 1, 0]);
    assert!(kmp_search("hello world", "xyz").is_empty());
    assert!(rabin_karp_search("rust", "Rust").is_empty());
    assert_eq!(kmp_search("rust", "rust"), vec![0]);
}
