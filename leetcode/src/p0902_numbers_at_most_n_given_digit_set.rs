//! LeetCode 902. Numbers At Most N Given Digit Set (Hard)
//!
//! Count all valid numbers shorter than `n`, then scan `n`'s digits from left
//! to right: at each position add the choices of a smaller allowed digit
//! times the number of arbitrary suffixes, stopping if the current digit is
//! not allowed. Add one if every digit of `n` is allowed.
//! Time: O(10 * digits(n)). Space: O(digits(n)).

pub struct Solution;

impl Solution {
    pub fn at_most_n_given_digit_set(digits: Vec<String>, n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }

        let mut allowed: Vec<u8> = digits
            .iter()
            .map(|digit| digit.as_bytes()[0])
            .collect();
        allowed.sort_unstable();

        let bytes = n.to_string().into_bytes();
        let len = bytes.len();
        let base = allowed.len() as i64;
        let mut total: i64 = 0;

        // All numbers with fewer digits than n are automatically <= n.
        let mut power = 1i64; // base^length
        for _ in 1..len {
            power *= base;
            total += power;
        }

        for (i, &digit) in bytes.iter().enumerate() {
            let remaining = len - 1 - i;
            let mut suffix_count = 1i64;
            for _ in 0..remaining {
                suffix_count *= base;
            }

            let smaller = allowed.iter().filter(|&&d| d < digit).count() as i64;
            total += smaller * suffix_count;

            if !allowed.contains(&digit) {
                return total as i32;
            }
        }

        // n itself uses only allowed digits.
        (total + 1) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn digits(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn examples() {
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1", "3", "5", "7"]), 100),
            20
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1", "4", "9"]), 1_000_000_000),
            29_523
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1", "3", "5", "7"]), 1),
            1
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1", "3", "5", "7"]), 2),
            1
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1", "3", "5", "7"]), 10),
            4
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["7"]), 100),
            2
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["7"]), 6),
            0
        );
        assert_eq!(
            Solution::at_most_n_given_digit_set(digits(&["1"]), 0),
            0
        );
    }
}
