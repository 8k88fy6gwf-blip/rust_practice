//! LeetCode 84. Largest Rectangle in Histogram (Hard)
//!
//! Monotonic increasing stack of indices: when a lower bar appears, pop bars
//! and use the new stack top as the left boundary for their width.
//! Time: O(n), Space: O(n).

pub struct Solution;

impl Solution {
    pub fn largest_rectangle_area(heights: Vec<i32>) -> i32 {
        let n = heights.len();
        if n == 0 {
            return 0;
        }
        let mut stack: Vec<usize> = Vec::with_capacity(n);
        let mut best = 0i64;

        for i in 0..=n {
            let current = if i == n { 0 } else { heights[i] };
            while let Some(&top) = stack.last() {
                if heights[top] < current {
                    break;
                }
                stack.pop();
                let height = heights[top] as i64;
                let left = stack.last().map_or(0, |&idx| idx + 1);
                let width = (i - left) as i64;
                best = best.max(height * width);
            }
            if i < n {
                stack.push(i);
            }
        }

        best as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert_eq!(
            Solution::largest_rectangle_area(vec![2, 1, 5, 6, 2, 3]),
            10
        );
        assert_eq!(Solution::largest_rectangle_area(vec![2, 4]), 4);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::largest_rectangle_area(vec![]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![0]), 0);
        assert_eq!(Solution::largest_rectangle_area(vec![5]), 5);
        assert_eq!(Solution::largest_rectangle_area(vec![1, 1, 1, 1]), 4);
        assert_eq!(Solution::largest_rectangle_area(vec![5, 4, 3, 2, 1]), 9);
        assert_eq!(Solution::largest_rectangle_area(vec![2, 1, 2]), 3);
        assert_eq!(Solution::largest_rectangle_area(vec![0, 9, 0]), 9);
    }
}
