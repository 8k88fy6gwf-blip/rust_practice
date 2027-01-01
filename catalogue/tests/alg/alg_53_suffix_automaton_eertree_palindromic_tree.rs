fn brute_distinct_substrings(s: &str) -> usize {
    let chars: Vec<char> = s.chars().collect();
    let mut set = std::collections::HashSet::new();
    for i in 0..chars.len() {
        let mut buf = String::new();
        for j in i..chars.len() {
            buf.push(chars[j]);
            set.insert(buf.clone());
        }
    }
    set.len()
}

fn brute_count(haystack: &str, needle: &str) -> usize {
    let h: Vec<char> = haystack.chars().collect();
    let n: Vec<char> = needle.chars().collect();
    if n.is_empty() || n.len() > h.len() {
        return 0;
    }
    (0..=h.len() - n.len())
        .filter(|&i| h[i..i + n.len()] == n[..])
        .count()
}

fn brute_palindromes(s: &str) -> (usize, usize, usize) {
    let c: Vec<char> = s.chars().collect();
    let mut set = std::collections::HashSet::new();
    let mut total = 0usize;
    let mut longest = 0usize;
    for i in 0..c.len() {
        for j in i..c.len() {
            let slice = &c[i..=j];
            if slice.iter().eq(slice.iter().rev()) {
                total += 1;
                longest = longest.max(slice.len());
                set.insert(slice.iter().collect::<String>());
            }
        }
    }
    (set.len(), total, longest)
}

#[test]
fn sam_distinct_substrings_known_and_oracle() {
    let sam = SuffixAutomaton::new("ababa");
    assert_eq!(sam.distinct_substrings(), 9);
    assert_eq!(SuffixAutomaton::new("").distinct_substrings(), 0);
    assert_eq!(SuffixAutomaton::new("aaaa").distinct_substrings(), 4);
    for s in ["a", "ab", "mississippi", "abacaba", "banana", "abcabc"] {
        let sam = SuffixAutomaton::new(s);
        assert_eq!(sam.distinct_substrings(), brute_distinct_substrings(s), "s={s}");
    }
}

#[test]
fn sam_occurrences_and_contains() {
    let text = "mississippi";
    let sam = SuffixAutomaton::new(text);
    for pat in ["i", "ss", "ssi", "issi", "mississippi", "pi", "xyz", "sippi"] {
        assert_eq!(sam.occurrences(pat), brute_count(text, pat), "pat={pat}");
        assert_eq!(sam.contains(pat), brute_count(text, pat) > 0, "pat={pat}");
    }
    assert!(!sam.contains(""));
    assert_eq!(sam.occurrences(""), 0);
    let a = SuffixAutomaton::new("aaaa");
    assert_eq!(a.occurrences("aa"), 3);
    assert_eq!(a.occurrences("aaa"), 2);
    assert_eq!(a.occurrences("aaaaa"), 0);
}

#[test]
fn sam_longest_common_substring() {
    let a = SuffixAutomaton::new("banana");
    assert_eq!(a.longest_common_substring("ananas"), 5);
    assert_eq!(a.longest_common_substring("banana"), 6);
    assert_eq!(a.longest_common_substring("xyz"), 0);
    assert_eq!(a.longest_common_substring(""), 0);
    let b = SuffixAutomaton::new("ababc");
    assert_eq!(b.longest_common_substring("babca"), 4);
    let c = SuffixAutomaton::new("");
    assert_eq!(c.longest_common_substring("anything"), 0);
}

#[test]
fn eertree_known_and_brute_force_oracle() {
    let t = PalindromicTree::new("aabaa");
    assert_eq!(t.distinct_palindromes(), 5);
    assert_eq!(t.total_palindrome_occurrences(), 9);
    assert_eq!(t.longest_palindrome_len(), 5);

    let empty = PalindromicTree::new("");
    assert_eq!(empty.distinct_palindromes(), 0);
    assert_eq!(empty.total_palindrome_occurrences(), 0);
    assert_eq!(empty.longest_palindrome_len(), 0);

    for s in ["abacaba", "aaaa", "abba", "racecar", "abcde", "aabbaa"] {
        let tree = PalindromicTree::new(s);
        let (distinct, total, longest) = brute_palindromes(s);
        assert_eq!(tree.distinct_palindromes(), distinct, "s={s}");
        assert_eq!(tree.total_palindrome_occurrences(), total, "s={s}");
        assert_eq!(tree.longest_palindrome_len(), longest, "s={s}");
    }
}
