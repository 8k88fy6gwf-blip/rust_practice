//! LeetCode 239. Sliding Window Maximum (Hard)
//!
//! Monotonic deque of indices with strictly decreasing values; the front is
//! always the maximum of the current window.
//! Time: O(n), Space: O(k).

pub struct Solution;

impl Solution {
    pub fn max_sliding_window(nums: Vec<i32>, k: i32) -> Vec<i32> {
        use std::collections::VecDeque;

        if nums.is_empty() || k <= 0 {
            return Vec::new();
        }
        let k = k as usize;
        let mut dq: VecDeque<usize> = VecDeque::with_capacity(k);
        let mut res = Vec::with_capacity(nums.len().saturating_sub(k - 1));
        for (i, &x) in nums.iter().enumerate() {
            while let Some(&front) = dq.front() {
                if front + k <= i {
                    dq.pop_front();
                } else {
                    break;
                }
            }
            while let Some(&back) = dq.back() {
                if nums[back] <= x {
                    dq.pop_back();
                } else {
                    break;
                }
            }
            dq.push_back(i);
            if i + 1 >= k {
                res.push(nums[*dq.front().unwrap()]);
            }
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
            vec![3, 3, 5, 5, 6, 7]
        );
        assert_eq!(
            Solution::max_sliding_window(vec![1, -1], 1),
            vec![1, -1]
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(
            Solution::max_sliding_window(vec![1, 3, -1], 5),
            Vec::<i32>::new()
        );
        assert_eq!(
            Solution::max_sliding_window(vec![9, 11], 2),
            vec![11]
        );
        assert_eq!(
            Solution::max_sliding_window(vec![4, 3, 2, 1], 2),
            vec![4, 3, 2]
        );
        assert!(Solution::max_sliding_window(vec![], 3).is_empty());
    }
}
