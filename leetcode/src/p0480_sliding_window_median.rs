//! LeetCode 480. Sliding Window Median (Hard)
//!
//! Maintain the window as two ordered multisets (`BTreeMap<value, count>`):
//! `small` holds the lower half and `large` the upper half.  Rebalancing
//! keeps their sizes equal (even window) or `small` one larger (odd window),
//! so the median is read from the boundary values.
//!
//! Time: O(n * log k).  Space: O(k).

use std::collections::BTreeMap;

type Multiset = BTreeMap<i32, usize>;

fn add_one(map: &mut Multiset, value: i32) {
    *map.entry(value).or_insert(0) += 1;
}

fn remove_one(map: &mut Multiset, value: i32) {
    if let Some(count) = map.get_mut(&value) {
        if *count == 1 {
            map.remove(&value);
        } else {
            *count -= 1;
        }
    }
}

fn move_max(src: &mut Multiset, dst: &mut Multiset) {
    let value = *src.keys().next_back().unwrap();
    remove_one(src, value);
    add_one(dst, value);
}

fn move_min(src: &mut Multiset, dst: &mut Multiset) {
    let value = *src.keys().next().unwrap();
    remove_one(src, value);
    add_one(dst, value);
}

pub struct Solution;

impl Solution {
    pub fn median_sliding_window(nums: Vec<i32>, k: i32) -> Vec<f64> {
        let k = k as usize;
        if k == 0 || nums.is_empty() {
            return Vec::new();
        }

        let mut small: Multiset = BTreeMap::new();
        let mut large: Multiset = BTreeMap::new();
        let mut small_len = 0i32;
        let mut large_len = 0i32;

        let mut result = Vec::with_capacity(nums.len() - k + 1);

        for i in 0..nums.len() {
            let value = nums[i];
            if small.is_empty() || value <= *small.keys().next_back().unwrap() {
                add_one(&mut small, value);
                small_len += 1;
            } else {
                add_one(&mut large, value);
                large_len += 1;
            }

            if i >= k {
                let outgoing = nums[i - k];
                if small.contains_key(&outgoing) {
                    remove_one(&mut small, outgoing);
                    small_len -= 1;
                } else {
                    remove_one(&mut large, outgoing);
                    large_len -= 1;
                }
            }

            while small_len > large_len + 1 {
                move_max(&mut small, &mut large);
                small_len -= 1;
                large_len += 1;
            }
            while small_len < large_len {
                move_min(&mut large, &mut small);
                large_len -= 1;
                small_len += 1;
            }

            if i + 1 >= k {
                if small_len > large_len {
                    result.push(*small.keys().next_back().unwrap() as f64);
                } else {
                    let low = *small.keys().next_back().unwrap() as f64;
                    let high = *large.keys().next().unwrap() as f64;
                    result.push((low + high) / 2.0);
                }
            }
        }

        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: Vec<f64>, expected: &[f64]) {
        assert_eq!(actual.len(), expected.len());
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-9, "expected {e}, got {a}");
        }
    }

    #[test]
    fn leetcode_examples() {
        assert_close(
            Solution::median_sliding_window(vec![1, 3, -1, -3, 5, 3, 6, 7], 3),
            &[1.0, -1.0, -1.0, 3.0, 5.0, 6.0],
        );
        assert_close(
            Solution::median_sliding_window(vec![1, 2, 3, 4, 2, 3, 1, 4, 2], 3),
            &[2.0, 3.0, 3.0, 3.0, 2.0, 3.0, 2.0],
        );
    }

    #[test]
    fn edge_cases() {
        assert_close(
            Solution::median_sliding_window(vec![1, 2, 3, 4], 4),
            &[2.5],
        );
        assert_close(
            Solution::median_sliding_window(vec![5, 5, 5], 2),
            &[5.0, 5.0],
        );
        assert_close(
            Solution::median_sliding_window(vec![7], 1),
            &[7.0],
        );
        assert_close(
            Solution::median_sliding_window(vec![4, 1, 3, 2], 2),
            &[2.5, 2.0, 2.5],
        );
        assert_eq!(Solution::median_sliding_window(vec![], 0), Vec::<f64>::new());
    }
}
