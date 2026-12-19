//! LeetCode 828. Count Unique Characters of All Substrings of a Given String (Hard)
//!
//! For each occurrence of a character with previous occurrence `p` and next
//! occurrence `q` (out-of-range occurrences are -1 and n), it is unique in
//! exactly `(i - p) * (q - i)` substrings. Sum over all occurrences.
//! Time: O(n). Space: O(1) (fixed 26-letter alphabet).

pub struct Solution;

impl Solution {
    pub fn unique_letter_string(s: String) -> i32 {
        let n = s.len() as i32;
        let mut last = [-1i32; 26];
        let mut second_last = [-1i32; 26];
        let mut total: i64 = 0;

        for (i, byte) in s.bytes().enumerate() {
            let idx = (byte - b'A') as usize;
            let i = i as i32;
            if last[idx] != -1 {
                // The previous occurrence now has a known next occurrence.
                let p = last[idx] as i64;
                let p2 = second_last[idx] as i64;
                total += (p - p2) * (i as i64 - p);
            }
            second_last[idx] = last[idx];
            last[idx] = i;
        }

        for idx in 0..26 {
            if last[idx] != -1 {
                let p = last[idx] as i64;
                let p2 = second_last[idx] as i64;
                total += (p - p2) * (n as i64 - p);
            }
        }

        total as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(Solution::unique_letter_string("ABC".to_string()), 10);
        assert_eq!(Solution::unique_letter_string("ABA".to_string()), 8);
        assert_eq!(Solution::unique_letter_string("LEETCODE".to_string()), 92);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::unique_letter_string("A".to_string()), 1);
        assert_eq!(Solution::unique_letter_string("AAAA".to_string()), 4);
        assert_eq!(Solution::unique_letter_string("ABAB".to_string()), 12);
        assert_eq!(Solution::unique_letter_string(String::new()), 0);
    }
}
