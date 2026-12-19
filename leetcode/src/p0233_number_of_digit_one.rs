//! LeetCode 233. Number of Digit One (Hard)
//!
//! For each decimal place `factor`, count how many times digit `1` appears
//! there using the higher digits, the current digit, and the lower digits.
//! Time: O(log10 n), Space: O(1).

pub struct Solution;

impl Solution {
    pub fn count_digit_one(n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        let n = n as i64;
        let mut count = 0i64;
        let mut factor = 1i64;
        while factor <= n {
            let lower = n % factor;
            let cur = (n / factor) % 10;
            let higher = n / (factor * 10);
            count += higher * factor;
            if cur == 1 {
                count += lower + 1;
            } else if cur > 1 {
                count += factor;
            }
            if factor > n / 10 {
                break;
            }
            factor *= 10;
        }
        count as i32
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::count_digit_one(13), 6);
        assert_eq!(Solution::count_digit_one(0), 0);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_digit_one(1), 1);
        assert_eq!(Solution::count_digit_one(9), 1);
        assert_eq!(Solution::count_digit_one(10), 2);
        assert_eq!(Solution::count_digit_one(100), 21);
        assert_eq!(Solution::count_digit_one(1000), 301);
        assert_eq!(Solution::count_digit_one(824883294), 767944060);
    }

    #[test]
    fn brute_force_small() {
        for n in 0..=200 {
            let expected: i32 = (1..=n)
                .flat_map(|x| x.to_string().chars().collect::<Vec<_>>())
                .filter(|&c| c == '1')
                .count() as i32;
            assert_eq!(Solution::count_digit_one(n), expected, "n = {n}");
        }
    }
}
