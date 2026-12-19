//! LeetCode 691. Stickers to Spell Word (Hard)
//!
//! Bitmask DP over subsets of target positions already covered. From each state,
//! pick the first uncovered target character and try every sticker containing it;
//! greedily match the sticker's multiset of letters against uncovered positions
//! to form the next mask. Transitions always add bits, so masks can be processed
//! in increasing numeric order.
//! Time O(2^n * S * n) for target length n and S stickers, space O(2^n).

pub struct Solution;

impl Solution {
    pub fn min_stickers(stickers: Vec<String>, target: String) -> i32 {
        let t: Vec<usize> = target.bytes().map(|b| (b - b'a') as usize).collect();
        let n = t.len();
        if n == 0 {
            return 0;
        }

        // Convert each sticker to letter counts.
        let mut counts: Vec<[i32; 26]> = Vec::new();
        for s in &stickers {
            let mut c = [0i32; 26];
            for b in s.bytes() {
                c[(b - b'a') as usize] += 1;
            }
            counts.push(c);
        }

        let states = 1usize << n;
        let full = states - 1;
        let inf = i32::MAX / 2;
        let mut dp = vec![inf; states];
        dp[0] = 0;

        for mask in 0..states {
            if dp[mask] == inf || mask == full {
                continue;
            }
            // Lowest uncovered position (must be covered next).
            let first = (!mask).trailing_zeros() as usize;
            let need = t[first];

            for c in &counts {
                if c[need] == 0 {
                    continue;
                }
                let mut avail = *c;
                let mut next_mask = mask;
                for i in 0..n {
                    if next_mask & (1 << i) == 0 && avail[t[i]] > 0 {
                        avail[t[i]] -= 1;
                        next_mask |= 1 << i;
                    }
                }
                if next_mask != mask {
                    let cand = dp[mask] + 1;
                    if cand < dp[next_mask] {
                        dp[next_mask] = cand;
                    }
                }
            }
        }

        if dp[full] >= inf {
            -1
        } else {
            dp[full]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let stickers = vec![
            "with".to_string(),
            "example".to_string(),
            "science".to_string(),
        ];
        assert_eq!(Solution::min_stickers(stickers, "thehat".to_string()), 3);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::min_stickers(vec!["a".to_string()], "a".to_string()),
            1
        );
        assert_eq!(
            Solution::min_stickers(vec!["a".to_string()], "aaa".to_string()),
            3
        );
        assert_eq!(
            Solution::min_stickers(vec!["ab".to_string(), "a".to_string()], "aba".to_string()),
            2
        );
        assert_eq!(
            Solution::min_stickers(vec!["ab".to_string(), "ba".to_string()], "ab".to_string()),
            1
        );
        // Impossible target character.
        assert_eq!(
            Solution::min_stickers(
                vec!["notice".to_string(), "possible".to_string()],
                "basic".to_string()
            ),
            -1
        );
        // Sticker with repeated letters can only cover as many as it has.
        assert_eq!(
            Solution::min_stickers(vec!["aaab".to_string()], "aaa".to_string()),
            1
        );
        assert_eq!(
            Solution::min_stickers(vec!["aaab".to_string()], "aaaa".to_string()),
            2
        );
    }
}
