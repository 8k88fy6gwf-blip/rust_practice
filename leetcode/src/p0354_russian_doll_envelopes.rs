//! LeetCode 354. Russian Doll Envelopes (Hard)
//!
//! Sort by width ascending and, for equal widths, height descending. Then the
//! answer is the length of the strictly increasing subsequence of heights,
//! computed with patience sorting in O(n log n).

pub struct Solution;

impl Solution {
    pub fn max_envelopes(mut envelopes: Vec<Vec<i32>>) -> i32 {
        if envelopes.is_empty() {
            return 0;
        }
        envelopes.sort_unstable_by(|a, b| a[0].cmp(&b[0]).then_with(|| b[1].cmp(&a[1])));

        let mut tails: Vec<i32> = Vec::new();
        for e in &envelopes {
            let h = e[1];
            let pos = tails.partition_point(|&x| x < h);
            if pos == tails.len() {
                tails.push(h);
            } else {
                tails[pos] = h;
            }
        }
        tails.len() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let env = vec![vec![5, 4], vec![6, 4], vec![6, 7], vec![2, 3]];
        assert_eq!(Solution::max_envelopes(env), 3);
    }

    #[test]
    fn example_2() {
        let env = vec![vec![1, 1], vec![1, 1], vec![1, 1]];
        assert_eq!(Solution::max_envelopes(env), 1);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_envelopes(vec![]), 0);
        assert_eq!(Solution::max_envelopes(vec![vec![2, 3]]), 1);
        // Equal width cannot nest even with increasing height.
        assert_eq!(
            Solution::max_envelopes(vec![vec![1, 2], vec![1, 3], vec![1, 4]]),
            1
        );
        // Strictly increasing both dimensions.
        assert_eq!(
            Solution::max_envelopes(vec![vec![1, 1], vec![2, 2], vec![3, 3]]),
            3
        );
    }
}
