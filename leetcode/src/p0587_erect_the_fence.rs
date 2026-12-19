//! LeetCode 587. Erect the Fence (Hard)
//!
//! Andrew's monotone chain convex hull, but keeping collinear points on the hull
//! (pop only on strictly clockwise turns), which yields exactly the fence trees.
//! Time O(n log n), space O(n).

pub struct Solution;

fn cross(o: [i32; 2], a: [i32; 2], b: [i32; 2]) -> i64 {
    (a[0] as i64 - o[0] as i64) * (b[1] as i64 - o[1] as i64)
        - (a[1] as i64 - o[1] as i64) * (b[0] as i64 - o[0] as i64)
}

impl Solution {
    pub fn outer_trees(trees: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let mut pts: Vec<[i32; 2]> = trees.iter().map(|t| [t[0], t[1]]).collect();
        pts.sort_unstable();
        pts.dedup();

        if pts.len() <= 2 {
            return pts.into_iter().map(|p| p.to_vec()).collect();
        }

        let mut lower: Vec<[i32; 2]> = Vec::new();
        for &p in &pts {
            while lower.len() >= 2
                && cross(lower[lower.len() - 2], lower[lower.len() - 1], p) < 0
            {
                lower.pop();
            }
            lower.push(p);
        }

        let mut upper: Vec<[i32; 2]> = Vec::new();
        for &p in pts.iter().rev() {
            while upper.len() >= 2
                && cross(upper[upper.len() - 2], upper[upper.len() - 1], p) < 0
            {
                upper.pop();
            }
            upper.push(p);
        }

        // Drop each hull's shared endpoint, then merge and deduplicate
        // (needed for collinear inputs where points appear in both hulls).
        lower.pop();
        upper.pop();
        lower.extend(upper);
        lower.sort_unstable();
        lower.dedup();

        lower.into_iter().map(|p| p.to_vec()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted(mut v: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        v.sort();
        v
    }

    #[test]
    fn examples() {
        let trees = vec![
            vec![1, 1],
            vec![2, 2],
            vec![2, 0],
            vec![1, 0],
            vec![2, 1],
            vec![1, 2],
        ];
        let expected = vec![
            vec![1, 0],
            vec![1, 1],
            vec![1, 2],
            vec![2, 0],
            vec![2, 1],
            vec![2, 2],
        ];
        assert_eq!(
            sorted(Solution::outer_trees(trees)),
            sorted(expected)
        );

        let collinear = vec![vec![1, 2], vec![2, 2], vec![4, 2]];
        let expected_collinear = vec![vec![1, 2], vec![2, 2], vec![4, 2]];
        assert_eq!(
            sorted(Solution::outer_trees(collinear)),
            sorted(expected_collinear)
        );
    }

    #[test]
    fn edge_cases() {
        // Interior point must be excluded.
        let trees = vec![
            vec![0, 0],
            vec![0, 4],
            vec![4, 0],
            vec![4, 4],
            vec![2, 2],
        ];
        let expected = vec![vec![0, 0], vec![0, 4], vec![4, 0], vec![4, 4]];
        assert_eq!(sorted(Solution::outer_trees(trees)), sorted(expected));

        // Single and two points.
        assert_eq!(
            Solution::outer_trees(vec![vec![5, 5]]),
            vec![vec![5, 5]]
        );
        assert_eq!(
            sorted(Solution::outer_trees(vec![vec![1, 1], vec![2, 2]])),
            vec![vec![1, 1], vec![2, 2]]
        );

        // Duplicate points.
        let dup = vec![vec![0, 0], vec![0, 0], vec![2, 0], vec![0, 2]];
        let expected_dup = vec![vec![0, 0], vec![0, 2], vec![2, 0]];
        assert_eq!(sorted(Solution::outer_trees(dup)), sorted(expected_dup));
    }
}
