//! LeetCode 472. Concatenated Words (Hard)
//!
//! Sort the words by length and build a trie incrementally.  When processing
//! a word, the trie contains only strictly shorter words, so a word is a
//! concatenation exactly when it can be segmented into at least two trie
//! words.  Segmentation is checked with dynamic programming along the word.
//!
//! Time: O(L^2) for a word of length L in the worst case.  Space: O(total
//! characters in the input).

struct TrieNode {
    children: [Option<usize>; 26],
    is_word: bool,
}

impl TrieNode {
    fn new() -> Self {
        Self {
            children: [None; 26],
            is_word: false,
        }
    }
}

pub struct Solution;

impl Solution {
    pub fn find_all_concatenated_words(words: Vec<String>) -> Vec<String> {
        let mut ordered: Vec<String> = words.into_iter().filter(|w| !w.is_empty()).collect();
        ordered.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));

        let mut trie = vec![TrieNode::new()];
        let mut result = Vec::new();

        for word in ordered {
            if Self::min_parts(&word, &trie) >= 2 {
                result.push(word.clone());
            }
            Self::insert(&mut trie, &word);
        }

        result.sort();
        result
    }

    fn insert(trie: &mut Vec<TrieNode>, word: &str) {
        let mut node = 0usize;
        for &byte in word.as_bytes() {
            let c = (byte - b'a') as usize;
            let next = match trie[node].children[c] {
                Some(next) => next,
                None => {
                    let next = trie.len();
                    trie.push(TrieNode::new());
                    trie[node].children[c] = Some(next);
                    next
                }
            };
            node = next;
        }
        trie[node].is_word = true;
    }

    fn min_parts(word: &str, trie: &[TrieNode]) -> u32 {
        let bytes = word.as_bytes();
        let n = bytes.len();
        let mut dp = vec![u32::MAX; n + 1];
        dp[0] = 0;

        for i in 0..n {
            if dp[i] == u32::MAX {
                continue;
            }
            let mut node = 0usize;
            for j in i..n {
                let c = (bytes[j] - b'a') as usize;
                match trie[node].children[c] {
                    Some(next) => node = next,
                    None => break,
                }
                if trie[node].is_word {
                    let candidate = dp[i] + 1;
                    if candidate < dp[j + 1] {
                        dp[j + 1] = candidate;
                    }
                }
            }
        }

        if dp[n] == u32::MAX {
            0
        } else {
            dp[n]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(words: &[&str]) -> Vec<String> {
        let mut v: Vec<String> = words.iter().map(|s| s.to_string()).collect();
        v.sort();
        v
    }

    #[test]
    fn leetcode_examples() {
        let words = vec![
            "cat",
            "cats",
            "catsdogcats",
            "dog",
            "dogcatsdog",
            "hippopotamuses",
            "rat",
            "ratcatdogcat",
        ]
        .into_iter()
        .map(String::from)
        .collect();
        assert_eq!(
            Solution::find_all_concatenated_words(words),
            sorted(&["catsdogcats", "dogcatsdog", "ratcatdogcat"])
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::find_all_concatenated_words(vec![]),
            Vec::<String>::new()
        );
        assert_eq!(
            Solution::find_all_concatenated_words(vec!["a".to_string()]),
            Vec::<String>::new()
        );
        assert_eq!(
            Solution::find_all_concatenated_words(
                vec!["a", "b", "ab", "abc"]
                    .into_iter()
                    .map(String::from)
                    .collect()
            ),
            sorted(&["ab"])
        );
        // Repeated pieces and longer chains.
        assert_eq!(
            Solution::find_all_concatenated_words(
                vec!["a", "aa", "aaa", "aaaa"]
                    .into_iter()
                    .map(String::from)
                    .collect()
            ),
            sorted(&["aa", "aaa", "aaaa"])
        );
    }
}
