#[test]
fn eertree_distinct_and_longest() {
    let s = b"abacaba";
    let et = Eertree::build(s);
    // Distinct: a, b, c, aba, aca, bacab, abacaba -> 7
    assert_eq!(et.distinct_count(), 7);
    assert_eq!(et.longest_palindrome(), (0, 7));
    // Occurrences: a(4), b(2), c(1), aba(2), aca(1), bacab(1), abacaba(1) -> 12
    assert_eq!(et.total_occurrences(), 12);
}

#[test]
fn eertree_matches_brute_force() {
    use std::collections::HashSet;

    let s = b"aaaabbbabaab";
    let et = Eertree::build(s);

    let mut distinct = HashSet::new();
    let mut total = 0usize;
    let mut max_len = 0usize;
    for i in 0..s.len() {
        for j in i + 1..=s.len() {
            let sub = &s[i..j];
            if sub.iter().eq(sub.iter().rev()) {
                distinct.insert(sub);
                total += 1;
                max_len = max_len.max(sub.len());
            }
        }
    }
    assert_eq!(et.distinct_count(), distinct.len());
    assert_eq!(et.total_occurrences(), total);
    let (st, len) = et.longest_palindrome();
    assert_eq!(len, max_len);
    assert!(s[st..st + len].iter().eq(s[st..st + len].iter().rev()));
}

#[test]
fn eertree_empty_and_single() {
    let empty = Eertree::build(b"");
    assert_eq!(empty.distinct_count(), 0);
    assert_eq!(empty.total_occurrences(), 0);
    assert_eq!(empty.longest_palindrome(), (0, 0));

    let single = Eertree::build(b"z");
    assert_eq!(single.distinct_count(), 1);
    assert_eq!(single.total_occurrences(), 1);
    assert_eq!(single.longest_palindrome(), (0, 1));
}
