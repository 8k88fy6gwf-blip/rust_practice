//! LeetCode 327. Count of Range Sum (Hard)
//!
//! Convert range sums into differences of prefix sums, then use merge sort on
//! the prefix sums: each recursive step counts cross-half pairs with two
//! monotone pointers while merging the two sorted halves.
//! Time O(n log n), space O(n).

pub struct Solution;

impl Solution {
    pub fn count_range_sum(nums: Vec<i32>, lower: i32, upper: i32) -> i32 {
        let n = nums.len();
        let mut prefix = Vec::with_capacity(n + 1);
        let mut sum = 0i64;
        prefix.push(0i64);
        for &x in &nums {
            sum += x as i64;
            prefix.push(sum);
        }

        let mut buf = vec![0i64; n + 1];
        let count = Self::sort_count(&mut prefix, &mut buf, 0, n + 1, lower as i64, upper as i64);
        count as i32
    }

    fn sort_count(
        a: &mut [i64],
        buf: &mut [i64],
        lo: usize,
        hi: usize,
        lower: i64,
        upper: i64,
    ) -> i64 {
        if hi - lo <= 1 {
            return 0;
        }
        let mid = lo + (hi - lo) / 2;
        let mut count = Self::sort_count(a, buf, lo, mid, lower, upper)
            + Self::sort_count(a, buf, mid, hi, lower, upper);

        // Both halves are sorted. For j in right half, count i in left half
        // with lower <= a[j] - a[i] <= upper, i.e. a[j] - upper <= a[i] <= a[j] - lower.
        let mut l = lo;
        let mut r = lo;
        for j in mid..hi {
            let y = a[j];
            while l < mid && a[l] < y - upper {
                l += 1;
            }
            while r < mid && a[r] <= y - lower {
                r += 1;
            }
            count += (r - l) as i64;
        }

        // Merge the sorted halves.
        let (mut i, mut j, mut t) = (lo, mid, lo);
        while i < mid && j < hi {
            if a[i] <= a[j] {
                buf[t] = a[i];
                i += 1;
            } else {
                buf[t] = a[j];
                j += 1;
            }
            t += 1;
        }
        while i < mid {
            buf[t] = a[i];
            i += 1;
            t += 1;
        }
        while j < hi {
            buf[t] = a[j];
            j += 1;
            t += 1;
        }
        a[lo..hi].copy_from_slice(&buf[lo..hi]);

        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::count_range_sum(vec![-2, 5, -1], -2, 2), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::count_range_sum(vec![0], 0, 0), 1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::count_range_sum(vec![0, 0], 0, 0), 3);
        assert_eq!(Solution::count_range_sum(vec![1, 2, 3], 3, 3), 2);
        assert_eq!(Solution::count_range_sum(vec![], -1, 1), 0);
        assert_eq!(
            Solution::count_range_sum(vec![2147483647, 2147483647], 0, i32::MAX),
            2
        );
    }
}
