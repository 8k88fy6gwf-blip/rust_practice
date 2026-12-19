//! LeetCode 72. Edit Distance (Hard)
//!
//! Classic DP with rolling one-dimensional array: dp[j] is the distance
//! between the current prefix of one word and the length-j prefix of the
//! other. Time: O(m * n), Space: O(min(m, n)).

pub struct Solution;

impl Solution {
    pub fn min_distance(word1: String, word2: String) -> i32 {
        let (a, b) = if word1.len() >= word2.len() {
            (word1.as_bytes(), word2.as_bytes())
        } else {
            (word2.as_bytes(), word1.as_bytes())
        };
        let (m, n) = (a.len(), b.len());

        let mut dp: Vec<usize> = (0..=n).collect();
        for i in 1..=m {
            let mut prev = dp[0];
            dp[0] = i;
            for j in 1..=n {
                let temp = dp[j];
                let cost = usize::from(a[i - 1] != b[j - 1]);
                dp[j] = (dp[j] + 1).min(dp[j - 1] + 1).min(prev + cost);
                prev = temp;
            }
        }

        dp[n] as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::min_distance("horse".to_string(), "ros".to_string()),
            3
        );
        assert_eq!(
            Solution::min_distance("intention".to_string(), "execution".to_string()),
            5
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::min_distance("".to_string(), "".to_string()),
            0
        );
        assert_eq!(
            Solution::min_distance("abc".to_string(), "".to_string()),
            3
        );
        assert_eq!(
            Solution::min_distance("".to_string(), "abc".to_string()),
            3
        );
        assert_eq!(
            Solution::min_distance("abc".to_string(), "abc".to_string()),
            0
        );
        assert_eq!(
            Solution::min_distance("a".to_string(), "b".to_string()),
            1
        );
        assert_eq!(
            Solution::min_distance("kitten".to_string(), "sitting".to_string()),
            3
        );
    }
}
