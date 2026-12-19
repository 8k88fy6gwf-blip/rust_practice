//! LeetCode 0765. Couples Holding Hands (Hard)
//!
//! For each pair of seats, if the two occupants are not partners, swap the
//! second occupant with the first one's partner. A position array keeps each
//! swap O(1), and each swap permanently fixes one couple.
//! Time O(n), space O(n).

pub struct Solution;

impl Solution {
    pub fn min_swaps_couples(row: Vec<i32>) -> i32 {
        let n = row.len();
        let mut row = row;
        let mut pos = vec![0usize; n];
        for (i, &person) in row.iter().enumerate() {
            pos[person as usize] = i;
        }

        let mut swaps = 0;
        for pair in 0..n / 2 {
            let i = 2 * pair;
            let partner = row[i] ^ 1;
            if row[i + 1] == partner {
                continue;
            }
            let j = pos[partner as usize];
            let displaced = row[i + 1];
            row.swap(i + 1, j);
            pos[partner as usize] = i + 1;
            pos[displaced as usize] = j;
            swaps += 1;
        }
        swaps
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        assert_eq!(Solution::min_swaps_couples(vec![0, 2, 1, 3]), 1);
    }

    #[test]
    fn example_2() {
        assert_eq!(Solution::min_swaps_couples(vec![3, 2, 0, 1]), 0);
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::min_swaps_couples(vec![1, 0]), 0);
        assert_eq!(Solution::min_swaps_couples(vec![0, 1, 2, 3]), 0);
        assert_eq!(Solution::min_swaps_couples(vec![1, 2, 0, 3]), 1);
        assert_eq!(Solution::min_swaps_couples(vec![0, 2, 4, 1, 3, 5]), 2);
        assert_eq!(
            Solution::min_swaps_couples(vec![5, 4, 3, 2, 1, 0]),
            0
        );
        assert_eq!(Solution::min_swaps_couples(vec![5, 0, 4, 1, 3, 2]), 1);
    }
}
