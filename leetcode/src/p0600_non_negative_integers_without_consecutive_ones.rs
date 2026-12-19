//! LeetCode 600. Non-negative Integers without Consecutive Ones (Hard)
//!
//! Scan the bits of `num` from most significant to least significant. Whenever a
//! set bit is found, all valid numbers matching the prefix above and placing 0
//! here contribute `fib(i + 2)` possibilities for the remaining `i` bits. Stop if
//! `num` itself has two consecutive ones; otherwise add one for `num` itself.
//! Time O(log num), space O(log num) (or O(1) with a small table).

pub struct Solution;

impl Solution {
    pub fn find_integers(num: i32) -> i32 {
        // f[i] = number of valid (no adjacent 1s) bit strings of length i
        // (leading zeros allowed) = Fibonacci(i + 2).
        let mut f = [0i32; 32];
        f[0] = 1;
        f[1] = 2;
        for i in 2..32 {
            f[i] = f[i - 1] + f[i - 2];
        }

        let mut res = 0;
        let mut prev_one = false;
        for i in (0..31).rev() {
            if (num >> i) & 1 == 1 {
                // Put 0 at this position; the lower i bits are free.
                res += f[i as usize];
                if prev_one {
                    // `num`'s own prefix has "11", so no valid numbers match it further.
                    return res;
                }
                prev_one = true;
            } else {
                prev_one = false;
            }
        }
        res + 1 // include `num` itself
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn is_valid(mut x: i32) -> bool {
        if x == 0 {
            return true;
        }
        let mut prev = 0;
        while x > 0 {
            let bit = x & 1;
            if bit == 1 && prev == 1 {
                return false;
            }
            prev = bit;
            x >>= 1;
        }
        true
    }

    #[test]
    fn examples() {
        assert_eq!(Solution::find_integers(5), 5);
        assert_eq!(Solution::find_integers(1), 2);
    }

    #[test]
    fn edge_cases_and_brute_force() {
        assert_eq!(Solution::find_integers(0), 1);
        assert_eq!(Solution::find_integers(2), 3);
        assert_eq!(Solution::find_integers(3), 3);
        assert_eq!(Solution::find_integers(10), 8);
        assert_eq!(Solution::find_integers(i32::MAX), 3524578);

        let mut expected = 0;
        for n in 0..=5000 {
            if is_valid(n) {
                expected += 1;
            }
            assert_eq!(Solution::find_integers(n), expected, "n = {}", n);
        }
    }
}
