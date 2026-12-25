#[test]
fn two_sum_sorted_cases() {
    assert_eq!(two_sum_sorted(&[2, 7, 11, 15], 9), Some((0, 1)));
    assert_eq!(two_sum_sorted(&[-5, -1, 0, 3, 8], 2), Some((1, 3)));
    assert_eq!(two_sum_sorted(&[1, 2, 3], 10), None);
    assert_eq!(two_sum_sorted(&[], 0), None);
    assert_eq!(two_sum_sorted(&[5], 5), None);
}

#[test]
fn longest_unique_substring_cases() {
    assert_eq!(longest_unique_substring("abcabcbb"), 3);
    assert_eq!(longest_unique_substring("bbbbb"), 1);
    assert_eq!(longest_unique_substring("pwwkew"), 3);
    assert_eq!(longest_unique_substring(""), 0);
    assert_eq!(longest_unique_substring("αβγαδ"), 4);
}

#[test]
fn min_window_substring_cases() {
    assert_eq!(min_window_substring("ADOBECODEBANC", "ABC"), Some("BANC"));
    assert_eq!(min_window_substring("a", "a"), Some("a"));
    assert_eq!(min_window_substring("a", "aa"), None);
    assert_eq!(min_window_substring("abcdef", ""), Some(""));
    assert_eq!(min_window_substring("cabwefgewcwaefgcf", "cae"), Some("cwae"));
}

#[test]
fn dedup_sorted_in_place_cases() {
    let mut a = [0, 0, 1, 1, 1, 2, 2, 3, 3, 4];
    let k = dedup_sorted_in_place(&mut a);
    assert_eq!(&a[..k], &[0, 1, 2, 3, 4]);

    let mut empty: [i64; 0] = [];
    assert_eq!(dedup_sorted_in_place(&mut empty), 0);
}
