//! LC-13: Advanced String Algorithms (KMP, Z-Algorithm & Manacher).
//!
//! Pure-`std` linear-time byte-slice pattern matching and palindrome analysis.

/// Compute the KMP prefix function `pi`, where `pi[i]` is the length of the
/// longest proper prefix of `s[..=i]` that is also a suffix of `s[..=i]`.
pub fn prefix_function(s: &[u8]) -> Vec<usize> {
    let _ = s;
    todo!()
}

/// Return all starting byte indices where `pattern` occurs inside `text`
/// (including overlapping matches). An empty pattern returns `0..=text.len()`.
pub fn kmp_search(text: &[u8], pattern: &[u8]) -> Vec<usize> {
    let _ = (text, pattern);
    todo!()
}

/// Compute the Z-array where `z[i]` is the length of the longest common prefix
/// between `s` and `s[i..]` (`z[0] == s.len()`).
pub fn z_algorithm(s: &[u8]) -> Vec<usize> {
    let _ = s;
    todo!()
}

/// Return `(start, len)` of the longest palindromic substring in `s` using
/// Manacher's O(n) algorithm. An empty slice returns `(0, 0)`.
pub fn longest_palindrome_manacher(s: &[u8]) -> (usize, usize) {
    let _ = s;
    todo!()
}
