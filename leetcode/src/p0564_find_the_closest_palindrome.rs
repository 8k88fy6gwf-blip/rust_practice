//! LeetCode 564. Find the Closest Palindrome (Hard)
//!
//! Mirror the first half of `n` for the prefix itself and its two neighbours
//! (prefix - 1, prefix, prefix + 1), and also consider the nearest length-changing
//! palindromes 10^(len-1) - 1 and 10^len + 1. Pick the candidate minimizing
//! (|candidate - n|, candidate). Time O(len) (big-int parsing aside, O(len^2) at
//! worst with i128), space O(len).

pub struct Solution;

impl Solution {
    pub fn nearest_palindromic(n: String) -> String {
        let len = n.len();
        let half = (len + 1) / 2;
        let target: i128 = n.parse().expect("valid integer string");
        let prefix: i128 = n[..half].parse().expect("valid prefix");

        let mut candidates: Vec<i128> = Vec::new();
        for delta in [-1i128, 0, 1] {
            let p = prefix + delta;
            if p <= 0 {
                continue;
            }
            let s = p.to_string();
            if s.len() != half {
                // Crossing a power-of-ten boundary changes the length; handled below.
                continue;
            }
            let mut pal = s.clone();
            // For odd length, leave out the middle digit when mirroring.
            let mirror = if len % 2 == 0 {
                &s[..]
            } else {
                &s[..s.len() - 1]
            };
            pal.extend(mirror.chars().rev());
            candidates.push(pal.parse().expect("palindrome fits in i128"));
        }

        // Length-changing candidates: 999...9 (len-1 digits) and 1000...001 (len+1 digits).
        let pow10 = 10i128.pow((len - 1) as u32);
        candidates.push(pow10 - 1);
        candidates.push(pow10 * 10 + 1);

        let best = candidates
            .into_iter()
            .filter(|&x| x != target)
            .min_by_key(|&x| ((x - target).abs(), x))
            .expect("at least one candidate differs from n");

        best.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::nearest_palindromic("123".to_string()), "121");
        assert_eq!(Solution::nearest_palindromic("1".to_string()), "0");
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::nearest_palindromic("10".to_string()), "9");
        assert_eq!(Solution::nearest_palindromic("11".to_string()), "9");
        assert_eq!(Solution::nearest_palindromic("99".to_string()), "101");
        assert_eq!(Solution::nearest_palindromic("999".to_string()), "1001");
        assert_eq!(Solution::nearest_palindromic("998".to_string()), "999");
        assert_eq!(Solution::nearest_palindromic("100".to_string()), "99");
        assert_eq!(Solution::nearest_palindromic("1000".to_string()), "999");
        assert_eq!(Solution::nearest_palindromic("1234".to_string()), "1221");
        assert_eq!(Solution::nearest_palindromic("12932".to_string()), "12921");
        assert_eq!(Solution::nearest_palindromic("12120".to_string()), "12121");
        assert_eq!(Solution::nearest_palindromic("2".to_string()), "1");
        assert_eq!(Solution::nearest_palindromic("9".to_string()), "8");
    }

    #[test]
    fn brute_force_small() {
        fn is_pal(x: i128) -> bool {
            let s = x.to_string();
            s == s.chars().rev().collect::<String>()
        }
        for n in 1i128..=2000 {
            let mut lo = n - 1;
            while !is_pal(lo) {
                lo -= 1;
            }
            let mut hi = n + 1;
            while !is_pal(hi) {
                hi += 1;
            }
            let expected = if n - lo <= hi - n { lo } else { hi };
            assert_eq!(
                Solution::nearest_palindromic(n.to_string()),
                expected.to_string(),
                "n = {}",
                n
            );
        }
    }
}
