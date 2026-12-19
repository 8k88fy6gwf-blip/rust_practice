//! LeetCode 0126. Word Ladder II (Hard)
//!
//! BFS from `begin_word` builds shortest distances to every reachable word;
//! a DFS then walks only edges that increase the distance by one, emitting all
//! shortest transformation sequences. Neighbors are generated on the fly.
//! Time O(N * L * 26 + output), space O(N * L + output), where N is the number
//! of words and L their length.

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    pub fn find_ladders(
        begin_word: String,
        end_word: String,
        word_list: Vec<String>,
    ) -> Vec<Vec<String>> {
        let mut words: HashSet<String> = word_list.into_iter().collect();
        if !words.contains(&end_word) {
            return Vec::new();
        }
        if begin_word == end_word {
            return vec![vec![begin_word]];
        }

        words.remove(&begin_word);
        let mut dist: HashMap<String, usize> = HashMap::new();
        dist.insert(begin_word.clone(), 0);

        let mut frontier = vec![begin_word.clone()];
        let mut level = 0usize;
        let mut end_dist = None;

        while !frontier.is_empty() {
            level += 1;
            let mut next = Vec::new();
            for word in &frontier {
                for neighbor in neighbors(word) {
                    if !words.remove(&neighbor) {
                        continue;
                    }
                    dist.insert(neighbor.clone(), level);
                    if neighbor == end_word {
                        end_dist = Some(level);
                    }
                    next.push(neighbor);
                }
            }
            if end_dist.is_some() {
                break;
            }
            frontier = next;
        }

        let Some(target_dist) = end_dist else {
            return Vec::new();
        };

        fn dfs(
            word: &str,
            path: &mut Vec<String>,
            dist: &HashMap<String, usize>,
            target: &str,
            target_dist: usize,
            result: &mut Vec<Vec<String>>,
        ) {
            if word == target {
                result.push(path.clone());
                return;
            }
            let current_dist = dist[word];
            if current_dist >= target_dist {
                return;
            }
            for neighbor in neighbors(word) {
                if dist.get(&neighbor) == Some(&(current_dist + 1)) {
                    path.push(neighbor.clone());
                    dfs(&neighbor, path, dist, target, target_dist, result);
                    path.pop();
                }
            }
        }

        let mut path = vec![begin_word.clone()];
        let mut result = Vec::new();
        dfs(
            &begin_word,
            &mut path,
            &dist,
            &end_word,
            target_dist,
            &mut result,
        );
        result.sort();
        result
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
        let result = Solution::find_ladders(
            "hit".to_string(),
            "cog".to_string(),
            strings(&["hot", "dot", "dog", "lot", "log", "cog"]),
        );
        let mut expected = vec![
            strings(&["hit", "hot", "dot", "dog", "cog"]),
            strings(&["hit", "hot", "lot", "log", "cog"]),
        ];
        expected.sort();
        assert_eq!(result, expected);
    }

    #[test]
    fn example_2() {
        let result = Solution::find_ladders(
            "hit".to_string(),
            "cog".to_string(),
            strings(&["hot", "dot", "dog", "lot", "log"]),
        );
        assert!(result.is_empty());
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::find_ladders(
                "hit".to_string(),
                "hot".to_string(),
                strings(&["hot"])
            ),
            vec![strings(&["hit", "hot"])]
        );
        assert_eq!(
            Solution::find_ladders("a".to_string(), "a".to_string(), strings(&["a"])),
            vec![strings(&["a"])]
        );
        assert!(Solution::find_ladders(
            "hit".to_string(),
            "cog".to_string(),
            Vec::new()
        )
        .is_empty());
    }

    #[test]
    fn multiple_paths_with_shared_prefixes() {
        let result = Solution::find_ladders(
            "red".to_string(),
            "tax".to_string(),
            strings(&["ted", "tex", "red", "tax", "tad", "den", "rex", "pee"]),
        );
        let mut expected = vec![
            strings(&["red", "ted", "tad", "tax"]),
            strings(&["red", "ted", "tex", "tax"]),
            strings(&["red", "rex", "tex", "tax"]),
        ];
        expected.sort();
        assert_eq!(result, expected);
    }
}
