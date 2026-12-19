//! LeetCode 818. Race Car (Hard)
//!
//! A reversal resets the speed magnitude to 1, so every maximal run of `A`
//! covers a Mersenne distance `2^k - 1`. Dynamic programming over distances:
//! either overshoot and come back, or reverse earlier and re-approach.
//! Time: O(target log target). Space: O(target).

pub struct Solution;

impl Solution {
    pub fn racecar(target: i32) -> i32 {
        if target <= 0 {
            return 0;
        }
        let n = target as usize;
        // dp[i] = minimum commands to reach position i from the start.
        let mut dp = vec![0i32; n + 1];

        for i in 1..=n {
            let mut k = 0u32;
            while (1usize << k) - 1 < i {
                k += 1;
            }
            let full = (1usize << k) - 1;

            if full == i {
                dp[i] = k as i32;
                continue;
            }

            // Accelerate k times to `full`, reverse, and cover the excess.
            let mut best = k as i32 + 1 + dp[full - i];

            // Accelerate k-1 times, reverse, accelerate j times backward,
            // reverse again, and then cover the remaining distance.
            for j in 0..k - 1 {
                let pos = (1usize << (k - 1)) - (1usize << j);
                let remaining = i - pos;
                best = best.min(k as i32 + j as i32 + 1 + dp[remaining]);
            }

            dp[i] = best;
        }

        dp[n]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::racecar(3), 2);
        assert_eq!(Solution::racecar(6), 5);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::racecar(1), 1);
        assert_eq!(Solution::racecar(2), 4);
        assert_eq!(Solution::racecar(4), 5);
        assert_eq!(Solution::racecar(10), 7);
        assert_eq!(Solution::racecar(15), 4);
        assert_eq!(Solution::racecar(0), 0);
    }
}
