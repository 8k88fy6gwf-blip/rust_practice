//! LeetCode 2376. Count Special Integers (Hard)
//!
//! Combinatorial digit counting: count all special numbers of shorter length,
//! then scan the prefix of n, at each position adding the choices of a
//! smaller unused digit times the falling factorial for the remaining slots.
//! Time: O(d^2) where d <= 10 is the number of digits. Space: O(d).

pub struct Solution;

impl Solution {
    pub fn count_special_numbers(n: i32) -> i32 {
        if n <= 0 {
            return 0;
        }
        let digits: Vec<usize> = n
            .to_string()
            .bytes()
            .map(|b| (b - b'0') as usize)
            .collect();
        let len = digits.len();
        let mut answer: i64 = 0;

        // All special numbers with fewer digits than n.
        for l in 1..len {
            let mut ways = 9i64;
            for pos in 1..l {
                ways *= (10 - pos) as i64;
            }
            answer += ways;
        }

        // Special numbers with the same number of digits as n, <= n.
        let mut used = 0u16;
        for (pos, &cur) in digits.iter().enumerate() {
            let start = if pos == 0 { 1 } else { 0 };
            let remaining = len - pos - 1;
            // After fixing this position, `available` digits are still unused.
            let available = 9 - pos;
            for d in start..cur {
                if used & (1u16 << d) == 0 {
                    let mut ways = 1i64;
                    for j in 0..remaining {
                        ways *= (available - j) as i64;
                    }
                    answer += ways;
                }
            }
            if used & (1u16 << cur) != 0 {
                return answer as i32;
            }
            used |= 1u16 << cur;
        }

        // n itself has all distinct digits.
        (answer + 1) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute_count(n: i32) -> i32 {
        (1..=n)
            .filter(|&x| {
                let mut mask = 0u16;
                let mut v = x;
                while v > 0 {
                    let digit = (v % 10) as u16;
                    if mask & (1 << digit) != 0 {
                        return false;
                    }
                    mask |= 1 << digit;
                    v /= 10;
                }
                true
            })
            .count() as i32
    }

    #[test]
    fn example_1() {
        assert_eq!(Solution::count_special_numbers(20), 19);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::count_special_numbers(135), 110);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_special_numbers(0), 0);
        assert_eq!(Solution::count_special_numbers(5), 5);
        assert_eq!(Solution::count_special_numbers(10), 10);
        assert_eq!(Solution::count_special_numbers(11), 10);
    }

    #[test]
    fn matches_brute_force_for_small_values() {
        for n in 0..=3000 {
            assert_eq!(
                Solution::count_special_numbers(n),
                brute_count(n),
                "mismatch at n = {n}"
            );
        }
    }
}
