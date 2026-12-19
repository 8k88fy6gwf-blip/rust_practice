//! LeetCode 321. Create Maximum Number (Hard)
//!
//! Try every split of the `k` digits between `nums1` and `nums2`. For each
//! split, extract the largest subsequence of the required length from each
//! array with a monotone stack, merge the two results greedily by comparing
//! remaining suffixes, and keep the best candidate.
//! Time O((m + n) * min(m, n, k)), space O(m + n).

pub struct Solution;

impl Solution {
    pub fn max_number(nums1: Vec<i32>, nums2: Vec<i32>, k: i32) -> Vec<i32> {
        let k = k as usize;
        let n1 = nums1.len();
        let n2 = nums2.len();

        let lo = k.saturating_sub(n2);
        let hi = k.min(n1);
        let mut best: Vec<i32> = Vec::new();
        if lo > hi {
            return best;
        }

        for take1 in lo..=hi {
            let take2 = k - take1;
            let a = Self::max_subsequence(&nums1, take1);
            let b = Self::max_subsequence(&nums2, take2);
            let candidate = Self::merge(&a, &b);
            if candidate > best {
                best = candidate;
            }
        }

        best
    }

    /// Largest subsequence of `nums` with exactly `t` elements.
    fn max_subsequence(nums: &[i32], t: usize) -> Vec<i32> {
        if t == 0 {
            return Vec::new();
        }
        let n = nums.len();
        let mut stack: Vec<i32> = Vec::with_capacity(n);
        for i in 0..n {
            let x = nums[i];
            while let Some(&top) = stack.last() {
                if top < x && stack.len() + (n - i) > t {
                    stack.pop();
                } else {
                    break;
                }
            }
            stack.push(x);
        }
        stack.truncate(t);
        stack
    }

    /// Lexicographically largest interleaving preserving order in both inputs.
    fn merge(a: &[i32], b: &[i32]) -> Vec<i32> {
        let mut res = Vec::with_capacity(a.len() + b.len());
        let (mut i, mut j) = (0, 0);
        while i < a.len() && j < b.len() {
            if a[i..] > b[j..] {
                res.push(a[i]);
                i += 1;
            } else {
                res.push(b[j]);
                j += 1;
            }
        }
        res.extend_from_slice(&a[i..]);
        res.extend_from_slice(&b[j..]);
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(
            Solution::max_number(vec![3, 4, 6, 5], vec![9, 1, 2, 5, 8, 3], 5),
            vec![9, 8, 6, 5, 3]
        );
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Solution::max_number(vec![6, 7], vec![6, 0, 4], 5),
            vec![6, 7, 6, 0, 4]
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::max_number(vec![2, 5, 6, 4], vec![], 3),
            vec![5, 6, 4]
        );
        assert_eq!(
            Solution::max_number(vec![], vec![2, 5, 6, 4], 3),
            vec![5, 6, 4]
        );
        assert_eq!(
            Solution::max_number(vec![1, 2], vec![3, 4], 0),
            Vec::<i32>::new()
        );
        assert_eq!(
            Solution::max_number(vec![2, 2], vec![2, 2], 4),
            vec![2, 2, 2, 2]
        );
        assert_eq!(Solution::max_number(vec![0], vec![0], 2), vec![0, 0]);
    }
}
