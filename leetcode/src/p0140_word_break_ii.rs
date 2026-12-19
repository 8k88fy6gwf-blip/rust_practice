//! LeetCode 0140. Word Break II (Hard)
//!
//! Memoized DFS over string indices: for each position, try every dictionary
//! word matching a prefix and append all valid suffix sentences.
//! Time O(n * max_word_len + output) with memoized suffix lists, space
//! O(n * output) for the cached suffix lists.

use std::collections::HashSet;

pub struct Solution;

impl Solution {
    pub fn word_break(s: String, word_dict: Vec<String>) -> Vec<String> {
        let bytes = s.as_bytes();
        let n = bytes.len();
        if n == 0 {
            return Vec::new();
        }

        let mut dict: HashSet<&[u8]> = HashSet::new();
        let mut max_len = 0usize;
        for word in &word_dict {
            let word_bytes = word.as_bytes();
            if !word_bytes.is_empty() {
                max_len = max_len.max(word_bytes.len());
                dict.insert(word_bytes);
            }
        }
        if dict.is_empty() {
            return Vec::new();
        }

        let mut memo: Vec<Option<Vec<String>>> = vec![None; n + 1];
        memo[n] = Some(vec![String::new()]);

        fn dfs(
            start: usize,
            bytes: &[u8],
            dict: &HashSet<&[u8]>,
            max_len: usize,
            memo: &mut [Option<Vec<String>>],
        ) -> Vec<String> {
            if let Some(cached) = memo[start].as_ref() {
                return cached.clone();
            }

            let mut sentences = Vec::new();
            let limit = max_len.min(bytes.len() - start);
            for len in 1..=limit {
                let end = start + len;
                if !dict.contains(&bytes[start..end]) {
                    continue;
                }
                let Ok(word) = std::str::from_utf8(&bytes[start..end]) else {
                    continue;
                };
                let suffixes = dfs(end, bytes, dict, max_len, memo);
                for suffix in suffixes {
                    if suffix.is_empty() {
                        sentences.push(word.to_string());
                    } else {
                        sentences.push(format!("{word} {suffix}"));
                    }
                }
            }

            memo[start] = Some(sentences.clone());
            sentences
        }

        dfs(0, bytes, &dict, max_len, &mut memo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn example_1() {
        let result = Solution::word_break(
            "catsanddog".to_string(),
            strings(&["cat", "cats", "and", "sand", "dog"]),
        );
        let mut expected = vec![
            "cats and dog".to_string(),
            "cat sand dog".to_string(),
        ];
        expected.sort();
        assert_eq!(result, expected);
    }

    #[test]
    fn example_2() {
        let result = Solution::word_break(
            "pineapplepenapple".to_string(),
            strings(&["apple", "pen", "applepen", "pine", "pineapple"]),
        );
        let mut expected = strings(&[
            "pine apple pen apple",
            "pine applepen apple",
            "pineapple pen apple",
        ]);
        expected.sort();
        assert_eq!(result, expected);
    }

    #[test]
    fn example_3() {
        let result = Solution::word_break(
            "catsandog".to_string(),
            strings(&["cats", "dog", "sand", "and", "cat"]),
        );
        assert!(result.is_empty());
    }

    #[test]
    fn edge_cases() {
        assert!(Solution::word_break("abc".to_string(), Vec::new()).is_empty());
        assert_eq!(
            Solution::word_break("a".to_string(), strings(&["a"])),
            vec!["a".to_string()]
        );
        assert_eq!(
            Solution::word_break("aa".to_string(), strings(&["a", "a"])),
            vec!["a a".to_string()]
        );
        let mut result = Solution::word_break("aaaa".to_string(), strings(&["a", "aa"]));
        let mut expected = strings(&["a a a a", "a a aa", "a aa a", "aa a a", "aa aa"]);
        result.sort();
        expected.sort();
        assert_eq!(result, expected);
    }
}
