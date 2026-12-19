//! LeetCode 854. K-Similar Strings (Hard)
//!
//! At the first mismatching position, the only useful swaps bring the needed
//! character there. Memoized DFS over strings explores those choices.
//! Time: exponential in the worst case (small n <= 20), heavily pruned.
//! Space: O(number of visited states * n).

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn k_similarity(s1: String, s2: String) -> i32 {
        let mut current = s1.into_bytes();
        let target = s2.into_bytes();
        let mut memo: HashMap<Vec<u8>, usize> = HashMap::new();
        solve(&mut current, &target, &mut memo) as i32
    }
}

fn solve(s: &mut [u8], target: &[u8], memo: &mut HashMap<Vec<u8>, usize>) -> usize {
    let n = s.len();
    let mut i = 0;
    while i < n && s[i] == target[i] {
        i += 1;
    }
    if i == n {
        return 0;
    }

    let key = s.to_vec();
    if let Some(&cached) = memo.get(&key) {
        return cached;
    }

    let mut best = n;
    let wanted = target[i];
    for j in i + 1..n {
        // Swapping with an already-correct equal character cannot help.
        if s[j] == wanted && s[j] != target[j] {
            s.swap(i, j);
            let candidate = 1 + solve(s, target, memo);
            if candidate < best {
                best = candidate;
            }
            s.swap(i, j);
        }
    }

    memo.insert(key, best);
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::k_similarity("ab".to_string(), "ba".to_string()),
            1
        );
        assert_eq!(
            Solution::k_similarity("abc".to_string(), "bca".to_string()),
            2
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::k_similarity("abc".to_string(), "abc".to_string()),
            0
        );
        assert_eq!(
            Solution::k_similarity("aabb".to_string(), "bbaa".to_string()),
            2
        );
        assert_eq!(
            Solution::k_similarity("abcdef".to_string(), "fabcde".to_string()),
            5
        );
        assert_eq!(Solution::k_similarity(String::new(), String::new()), 0);
    }
}
