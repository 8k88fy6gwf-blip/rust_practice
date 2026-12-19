//! LeetCode 336. Palindrome Pairs (Hard)
//!
//! Hash every word's reversal in a map. For each word, split it into prefix A
//! and suffix B at every position:
//! - if A is a palindrome, a partner equal to reverse(B) forms `partner + word`;
//! - if B is a palindrome, a partner equal to reverse(A) forms `word + partner`.
//! Duplicate index pairs are avoided by the `j != i` filter and a final dedup.
//! Time O(n * L^2) worst case (palindrome checks), space O(n * L).

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn palindrome_pairs(words: Vec<String>) -> Vec<Vec<i32>> {
        // Maps reversed word -> indices of words having that reversal.
        let mut rev_map: HashMap<String, Vec<usize>> = HashMap::new();
        for (i, w) in words.iter().enumerate() {
            let rev: String = w.chars().rev().collect();
            rev_map.entry(rev).or_default().push(i);
        }

        let mut result: Vec<Vec<i32>> = Vec::new();
        for (i, w) in words.iter().enumerate() {
            let len = w.len();
            for k in 0..=len {
                let a = &w[..k];
                let b = &w[k..];

                // Partner is reverse(a): word + reverse(a) is palindrome iff b is.
                if Self::is_palindrome(b) {
                    if let Some(indices) = rev_map.get(a) {
                        for &j in indices {
                            if j != i {
                                result.push(vec![i as i32, j as i32]);
                            }
                        }
                    }
                }

                // Partner is reverse(b): reverse(b) + word is palindrome iff a is.
                if Self::is_palindrome(a) {
                    if let Some(indices) = rev_map.get(b) {
                        for &j in indices {
                            if j != i {
                                result.push(vec![j as i32, i as i32]);
                            }
                        }
                    }
                }
            }
        }

        result.sort_unstable();
        result.dedup();
        result
    }

    fn is_palindrome(s: &str) -> bool {
        let b = s.as_bytes();
        let mut i = 0;
        let mut j = b.len();
        while i < j {
            j -= 1;
            if b[i] != b[j] {
                return false;
            }
            i += 1;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn example_1() {
        let input = words(&["abcd", "dcba", "lls", "s", "sssll"]);
        let mut expected = vec![vec![0, 1], vec![1, 0], vec![3, 2], vec![2, 4]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }

    #[test]
    fn example_2() {
        let input = words(&["bat", "tab", "cat"]);
        let mut expected = vec![vec![0, 1], vec![1, 0]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }

    #[test]
    fn edge_cases() {
        // Single word: no distinct pair.
        assert_eq!(Solution::palindrome_pairs(words(&["a"])), Vec::<Vec<i32>>::new());

        // Empty string pairs with every palindromic word in both orders.
        let input = words(&["a", "", "aba"]);
        let mut expected = vec![
            vec![0, 1],
            vec![1, 0],
            vec![1, 2],
            vec![2, 1],
        ];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);

        // Duplicate words with self-palindromes.
        let input = words(&["aa", "aa"]);
        let mut expected = vec![vec![0, 1], vec![1, 0]];
        expected.sort_unstable();
        assert_eq!(Solution::palindrome_pairs(input), expected);
    }
}
