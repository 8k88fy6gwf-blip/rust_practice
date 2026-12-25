#[test]
fn trie_insert_contains_and_prefix() {
    let mut trie = Trie::new();
    for w in ["apple", "app", "apricot", "bat", "app"] {
        trie.insert(w);
    }
    assert!(trie.contains("app"));
    assert!(trie.contains("apple"));
    assert!(!trie.contains("ap"));
    assert!(trie.starts_with("ap"));
    assert!(!trie.starts_with("cat"));
    assert_eq!(trie.count_prefix("ap"), 3);
    assert_eq!(trie.count_prefix("app"), 2);
    assert_eq!(trie.count_prefix(""), 4);
}

#[test]
fn trie_wildcard_search() {
    let mut trie = Trie::new();
    for w in ["bad", "dad", "mad", "pad"] {
        trie.insert(w);
    }
    assert!(trie.search_wildcard(".ad"));
    assert!(trie.search_wildcard("b.."));
    assert!(trie.search_wildcard("..."));
    assert!(!trie.search_wildcard(".."));
    assert!(!trie.search_wildcard("...."));
    assert!(!trie.search_wildcard("c.d"));
}

#[test]
fn trie_empty_word() {
    let mut trie = Trie::new();
    assert!(!trie.contains(""));
    trie.insert("");
    assert!(trie.contains(""));
    assert!(trie.search_wildcard(""));
    assert_eq!(trie.count_prefix(""), 1);
}
