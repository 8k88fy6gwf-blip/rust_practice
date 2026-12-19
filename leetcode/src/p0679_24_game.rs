//! LeetCode 679. 24 Game (Hard)
//!
//! Backtrack over all pairs of remaining values, applying +, -, *, / (both
//! orders for - and /) with exact reduced fractions to avoid floating-point
//! error. With four cards the search tree is tiny.
//! Time O(1) (bounded search over 4 numbers), space O(1).

pub struct Solution;

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    a
}

fn norm(num: i64, den: i64) -> (i64, i64) {
    let (mut n, mut d) = if den < 0 { (-num, -den) } else { (num, den) };
    let g = gcd(n.abs(), d);
    n /= g;
    d /= g;
    (n, d)
}

fn add(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    norm(a.0 * b.1 + b.0 * a.1, a.1 * b.1)
}

fn sub(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    norm(a.0 * b.1 - b.0 * a.1, a.1 * b.1)
}

fn mul(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    norm(a.0 * b.0, a.1 * b.1)
}

fn div(a: (i64, i64), b: (i64, i64)) -> (i64, i64) {
    norm(a.0 * b.1, a.1 * b.0)
}

fn solve(nums: &mut Vec<(i64, i64)>) -> bool {
    let n = nums.len();
    if n == 1 {
        return nums[0].0 == 24 * nums[0].1;
    }

    for i in 0..n {
        for j in (i + 1)..n {
            let a = nums[i];
            let b = nums[j];

            let mut rest: Vec<(i64, i64)> = Vec::with_capacity(n - 1);
            for k in 0..n {
                if k != i && k != j {
                    rest.push(nums[k]);
                }
            }

            let mut cands = Vec::with_capacity(6);
            cands.push(add(a, b));
            cands.push(sub(a, b));
            cands.push(sub(b, a));
            cands.push(mul(a, b));
            if b.0 != 0 {
                cands.push(div(a, b));
            }
            if a.0 != 0 {
                cands.push(div(b, a));
            }

            for c in cands {
                rest.push(c);
                if solve(&mut rest) {
                    return true;
                }
                rest.pop();
            }
        }
    }
    false
}

impl Solution {
    pub fn judge_point_24(cards: Vec<i32>) -> bool {
        if cards.len() != 4 {
            return false;
        }
        let mut nums: Vec<(i64, i64)> = cards.into_iter().map(|c| (c as i64, 1)).collect();
        solve(&mut nums)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        assert!(Solution::judge_point_24(vec![4, 1, 8, 7]));
        assert!(!Solution::judge_point_24(vec![1, 2, 1, 2]));
    }

    #[test]
    fn edge_cases() {
        // Requires fractional intermediate results: 8 / (3 - 8/3) = 24.
        assert!(Solution::judge_point_24(vec![3, 3, 8, 8]));
        assert!(!Solution::judge_point_24(vec![1, 1, 1, 1]));
        assert!(Solution::judge_point_24(vec![1, 2, 3, 4]));
        assert!(Solution::judge_point_24(vec![6, 6, 6, 6]));
        assert!(!Solution::judge_point_24(vec![1, 1, 1, 9]));
    }
}
