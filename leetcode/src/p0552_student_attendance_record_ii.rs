//! LeetCode 552. Student Attendance Record II (Hard)
//!
//! DP over the six valid states (number of 'A's so far in {0, 1}, trailing 'L' run in {0, 1, 2}).
//! Each step appends 'P', 'A' (only when no 'A' yet), or 'L' (only when trailing run < 2).
//! Time O(n), space O(1).

pub struct Solution;

impl Solution {
    pub fn check_record(n: i32) -> i32 {
        const MOD: i64 = 1_000_000_007;
        let mut dp = [[0i64; 3]; 2];
        dp[0][0] = 1;
        for _ in 0..n {
            let mut next = [[0i64; 3]; 2];
            for a in 0..2 {
                for l in 0..3 {
                    let cur = dp[a][l];
                    if cur == 0 {
                        continue;
                    }
                    // Append 'P': resets the trailing 'L' run.
                    next[a][0] = (next[a][0] + cur) % MOD;
                    // Append 'A': allowed only if no 'A' has been used.
                    if a == 0 {
                        next[1][0] = (next[1][0] + cur) % MOD;
                    }
                    // Append 'L': allowed only if fewer than two trailing 'L's.
                    if l < 2 {
                        next[a][l + 1] = (next[a][l + 1] + cur) % MOD;
                    }
                }
            }
            dp = next;
        }
        let total: i64 = dp.iter().flatten().sum();
        (total % MOD) as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brute(n: usize) -> i32 {
        // Enumerate all 3^n attendance records.
        let mut count = 0i32;
        let total = 3usize.pow(n as u32);
        for mut code in 0..total {
            let mut a_count = 0;
            let mut run_l = 0;
            let mut ok = true;
            for _ in 0..n {
                match code % 3 {
                    0 => {
                        run_l = 0;
                    }
                    1 => {
                        a_count += 1;
                        if a_count > 1 {
                            ok = false;
                            break;
                        }
                        run_l = 0;
                    }
                    _ => {
                        run_l += 1;
                        if run_l >= 3 {
                            ok = false;
                            break;
                        }
                    }
                }
                code /= 3;
            }
            if ok {
                count += 1;
            }
        }
        count
    }

    #[test]
    fn examples() {
        assert_eq!(Solution::check_record(1), 3);
        assert_eq!(Solution::check_record(2), 8);
        assert_eq!(Solution::check_record(10101), 183236316);
    }

    #[test]
    fn edge_and_brute_force() {
        assert_eq!(Solution::check_record(0), 1);
        assert_eq!(Solution::check_record(3), 19);
        for n in 0..=7usize {
            assert_eq!(Solution::check_record(n as i32), brute(n), "n = {}", n);
        }
    }
}
