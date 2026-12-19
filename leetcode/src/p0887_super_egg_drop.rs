//! LeetCode 887. Super Egg Drop (Hard)
//!
//! With `t` drops and `e` eggs, at most `dp[e]` floors can be resolved:
//! `floors(t, e) = floors(t - 1, e - 1) + floors(t - 1, e) + 1`.
//! Increment `t` until this capacity reaches `n`.
//! Time: O(k * answer). Space: O(k).

pub struct Solution;

impl Solution {
    pub fn super_egg_drop(k: i32, n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        let eggs = k.max(1) as usize;
        let floors = n as i64;
        let mut dp = vec![0i64; eggs + 1];
        let mut moves = 0;

        while dp[eggs] < floors {
            moves += 1;
            for e in (1..=eggs).rev() {
                dp[e] = (dp[e] + dp[e - 1] + 1).min(floors);
            }
        }

        moves
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::super_egg_drop(1, 2), 2);
        assert_eq!(Solution::super_egg_drop(2, 6), 3);
        assert_eq!(Solution::super_egg_drop(3, 14), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::super_egg_drop(1, 1), 1);
        assert_eq!(Solution::super_egg_drop(1, 10_000), 10_000);
        assert_eq!(Solution::super_egg_drop(100, 1), 1);
        assert_eq!(Solution::super_egg_drop(2, 0), 0);
        assert_eq!(Solution::super_egg_drop(2, 100), 14);
    }
}
