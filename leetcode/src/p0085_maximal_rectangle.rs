//! LeetCode 0085. Maximal Rectangle (Hard)
//!
//! Treat each row as the base of a histogram and compute the largest rectangle
//! in it with a monotonic stack; heights accumulate consecutive `'1'` cells.
//! Time O(m * n), space O(n).

pub struct Solution;

impl Solution {
    pub fn maximal_rectangle(matrix: Vec<Vec<char>>) -> i32 {
        if matrix.is_empty() || matrix[0].is_empty() {
            return 0;
        }
        let cols = matrix[0].len();
        let mut heights = vec![0usize; cols];
        let mut best = 0usize;

        for row in &matrix {
            for (c, &cell) in row.iter().enumerate() {
                if cell == '1' {
                    heights[c] += 1;
                } else {
                    heights[c] = 0;
                }
            }
            best = best.max(largest_histogram(&heights));
        }

        best as i32
    }
}

fn largest_histogram(heights: &[usize]) -> usize {
    let mut stack: Vec<usize> = Vec::with_capacity(heights.len() + 1);
    let mut best = 0usize;

    for i in 0..=heights.len() {
        let current = if i == heights.len() { 0 } else { heights[i] };
        while let Some(&top) = stack.last() {
            if heights[top] <= current {
                break;
            }
            stack.pop();
            let height = heights[top];
            let left = stack.last().map_or(0, |&idx| idx + 1);
            best = best.max(height * (i - left));
        }
        stack.push(i);
    }

    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(rows: &[&str]) -> Vec<Vec<char>> {
        rows.iter().map(|row| row.chars().collect()).collect()
    }

    #[test]
    fn example_1() {
        let input = matrix(&["10100", "10111", "11111", "10010"]);
        assert_eq!(Solution::maximal_rectangle(input), 6);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::maximal_rectangle(matrix(&["0"])), 0);
    }

    #[test]
    fn example_3() {
        assert_eq!(Solution::maximal_rectangle(matrix(&["1"])), 1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::maximal_rectangle(Vec::new()), 0);
        assert_eq!(Solution::maximal_rectangle(matrix(&["000", "000"])), 0);
        assert_eq!(Solution::maximal_rectangle(matrix(&["11", "11"])), 4);
        assert_eq!(
            Solution::maximal_rectangle(matrix(&["1111", "1111", "1111"])),
            12
        );
        assert_eq!(
            Solution::maximal_rectangle(matrix(&["10", "01", "10", "01"])),
            1
        );
        assert_eq!(
            Solution::maximal_rectangle(matrix(&["10", "10", "00", "01", "01"])),
            2
        );
    }
}
