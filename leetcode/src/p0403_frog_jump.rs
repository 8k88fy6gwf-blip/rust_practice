//! LeetCode 403. Frog Jump (Hard)
//!
//! Dynamic programming over `(stone, last_jump)`.  For every stone we keep the
//! set of jump lengths that can reach it, and propagate each one to the
//! candidate next stones at distances `jump - 1`, `jump`, and `jump + 1`.
//!
//! Time: O(n^2) worst case.  Space: O(n^2) worst case.

use std::collections::{HashMap, HashSet};

pub struct Solution;

impl Solution {
    pub fn can_cross(stones: Vec<i32>) -> bool {
        if stones.len() < 2 {
            return true;
        }

        let mut reachable: HashMap<i32, HashSet<i32>> =
            stones.iter().map(|&s| (s, HashSet::new())).collect();
        reachable.get_mut(&0).unwrap().insert(0);

        for &stone in &stones {
            let jumps: Vec<i32> = match reachable.get(&stone) {
                Some(set) if !set.is_empty() => set.iter().copied().collect(),
                _ => continue,
            };

            for jump in jumps {
                for delta in [-1i32, 0, 1] {
                    let Some(next_jump) = jump.checked_add(delta) else {
                        continue;
                    };
                    if next_jump <= 0 {
                        continue;
                    }
                    if let Some(next_stone) = stone.checked_add(next_jump) {
                        if let Some(set) = reachable.get_mut(&next_stone) {
                            set.insert(next_jump);
                        }
                    }
                }
            }
        }

        reachable
            .get(stones.last().unwrap())
            .is_some_and(|set| !set.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leetcode_examples() {
        assert!(Solution::can_cross(vec![0, 1, 3, 5, 6, 8, 12, 17]));
        assert!(!Solution::can_cross(vec![0, 1, 2, 3, 4, 8, 9, 11]));
    }

    #[test]
    fn edge_cases() {
        assert!(Solution::can_cross(vec![0, 1]));
        assert!(!Solution::can_cross(vec![0, 2]));
        assert!(Solution::can_cross(vec![0]));
        assert!(Solution::can_cross(vec![0, 1, 2]));
        assert!(!Solution::can_cross(vec![0, 1, 3, 6, 11]));
    }
}
