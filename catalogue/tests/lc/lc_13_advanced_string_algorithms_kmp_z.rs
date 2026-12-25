#[test]
fn kmp_prefix_and_search() {
    assert_eq!(prefix_function(b"ababaca"), vec![0, 0, 1, 2, 3, 0, 1]);
    assert_eq!(kmp_search(b"ababa", b"aba"), vec![0, 2]);
    assert_eq!(kmp_search(b"aaaaa", b"aa"), vec![0, 1, 2, 3]);
    assert_eq!(kmp_search(b"abcdef", b"gh"), vec![]);
    assert_eq!(kmp_search(b"abc", b""), vec![0, 1, 2, 3]);
}

#[test]
fn z_algorithm_cases() {
    assert_eq!(z_algorithm(b"aabxaabxcaabxaabxay"), vec![19, 1, 0, 0, 4, 1, 0, 0, 0, 8, 1, 0, 0, 5, 1, 0, 0, 1, 0]);
    assert_eq!(z_algorithm(b"aaaa"), vec![4, 3, 2, 1]);
    assert_eq!(z_algorithm(b""), vec![]);
}

#[test]
fn manacher_longest_palindrome() {
    let s1 = b"babad";
    let (st, len) = longest_palindrome_manacher(s1);
    assert_eq!(len, 3);
    assert!(&s1[st..st + len] == b"bab" || &s1[st..st + len] == b"aba");

    let s2 = b"forgeeksskeegfor";
    let (st2, len2) = longest_palindrome_manacher(s2);
    assert_eq!(&s2[st2..st2 + len2], b"geeksskeeg");

    assert_eq!(longest_palindrome_manacher(b"a"), (0, 1));
    assert_eq!(longest_palindrome_manacher(b""), (0, 0));
}
