//! LeetCode 0127. Word Ladder (Hard)
//!
//! Breadth-first search over one-letter mutations, removing discovered words
//! from the unvisited dictionary so each word is expanded at most once.
//! Neighbors are generated on the fly.
//! Time O(N * L * 26), space O(N * L), where N is the dictionary size and L
//! the word length.

use std::collections::{HashSet, VecDeque};

pub struct Solution;

impl Solution {
    pub fn ladder_length(
        begin_word: String,
        end_word: String,
        word_list: Vec<String>,
    ) -> i32 {
        let mut unvisited: HashSet<String> = word_list.into_iter().collect();
        if !unvisited.contains(&end_word) {
            return 0;
        }
        if begin_word == end_word {
            return 1;
        }
        unvisited.remove(&begin_word);

        let mut queue = VecDeque::new();
        queue.push_back((begin_word, 1));

        while let Some((word, steps)) = queue.pop_front() {
            for neighbor in neighbors(&word) {
                if neighbor == end_word {
                    return steps + 1;
                }
                if unvisited.remove(&neighbor) {
                    queue.push_back((neighbor, steps + 1));
                }
            }
        }

        0
    }
}

fn neighbors(word: &str) -> Vec<String> {
    let mut chars: Vec<char> = word.chars().collect();
    let mut result = Vec::with_capacity(chars.len() * 25);
    for i in 0..chars.len() {
        let original = chars[i];
        for c in 'a'..='z' {
            if c == original {
                continue;
            }
            chars[i] = c;
            result.push(chars.iter().collect());
        }
        chars[i] = original;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(words: &[&str]) -> Vec<String> {
        words.iter().map(|word| word.to_string()).collect()
    }

    #[test]
    fn example_1() {
        assert_eq!(
            Solution::ladder_length(
                "hit".to_string(),
                "cog".to_string(),
                strings(&["hot", "dot", "dog", "lot", "log", "cog"])
            ),
            5
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Solution::ladder_length(
                "hit".to_string(),
                "cog".to_string(),
                strings(&["hot", "dot", "dog", "lot", "log"])
            ),
            0
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::ladder_length("hit".to_string(), "hot".to_string(), strings(&["hot"])),
            2
        );
        assert_eq!(
            Solution::ladder_length(
                "hot".to_string(),
                "dog".to_string(),
                strings(&["hot", "dot", "dog"])
            ),
            3
        );
        assert_eq!(
            Solution::ladder_length("hot".to_string(), "hot".to_string(), strings(&["hot"])),
            1
        );
        assert_eq!(
            Solution::ladder_length("hot".to_string(), "hot".to_string(), strings(&["dog"])),
            0
        );
        assert_eq!(
            Solution::ladder_length("a".to_string(), "c".to_string(), strings(&["a", "b", "c"])),
            2
        );
    }
}
