//! LeetCode 0149. Max Points on a Line (Hard)
//!
//! For each anchor point, group all later points by their reduced direction
//! vector; duplicate points are counted separately and added to every line
//! through the anchor.
//! Time O(n^2), space O(n).

use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn max_points(points: Vec<Vec<i32>>) -> i32 {
        let n = points.len();
        if n <= 2 {
            return n as i32;
        }

        let mut best = 1usize;
        for i in 0..n {
            let mut slopes: HashMap<(i64, i64), usize> = HashMap::new();
            let mut same = 1usize;

            for j in i + 1..n {
                let dx = points[j][0] as i64 - points[i][0] as i64;
                let dy = points[j][1] as i64 - points[i][1] as i64;
                if dx == 0 && dy == 0 {
                    same += 1;
                    continue;
                }
                let g = gcd(dx.abs(), dy.abs());
                let (mut nx, mut ny) = (dx / g, dy / g);
                if nx < 0 || (nx == 0 && ny < 0) {
                    nx = -nx;
                    ny = -ny;
                }
                *slopes.entry((nx, ny)).or_insert(0) += 1;
            }

            let max_on_slope = slopes.values().copied().max().unwrap_or(0);
            best = best.max(same + max_on_slope);
        }

        best as i32
    }
}

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let remainder = a % b;
        a = b;
        b = remainder;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn points(coords: &[[i32; 2]]) -> Vec<Vec<i32>> {
        coords.iter().map(|p| vec![p[0], p[1]]).collect()
    }

    #[test]
    fn example_1() {
        assert_eq!(Solution::max_points(points(&[[1, 1], [2, 2], [3, 3]])), 3);
    }

    #[test]
    fn example_2() {
        assert_eq!(
            Solution::max_points(points(&[
                [1, 1],
                [3, 2],
                [5, 3],
                [4, 1],
                [2, 3],
                [1, 4],
            ])),
            4
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_points(Vec::new()), 0);
        assert_eq!(Solution::max_points(points(&[[0, 0]])), 1);
        assert_eq!(Solution::max_points(points(&[[0, 0], [1, 1]])), 2);
        assert_eq!(
            Solution::max_points(points(&[[0, 0], [0, 0], [0, 0]])),
            3
        );
        assert_eq!(
            Solution::max_points(points(&[[1, 1], [1, 1], [2, 2], [2, 2]])),
            4
        );
        assert_eq!(
            Solution::max_points(points(&[[0, 0], [0, 5], [0, 10], [1, 1]])),
            3
        );
        assert_eq!(
            Solution::max_points(points(&[[0, 0], [1, 1], [1, 2], [2, 2]])),
            3
        );
    }
}
