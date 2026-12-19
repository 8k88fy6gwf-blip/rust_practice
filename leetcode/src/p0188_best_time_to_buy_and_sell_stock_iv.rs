//! LeetCode 188. Best Time to Buy and Sell Stock IV (Hard)
//!
//! Dynamic programming over transactions: `hold[j]` is the best balance while
//! holding a stock with at most `j` transactions used, `cash[j]` is the best
//! balance without a stock. O(n * min(k, n/2)) time, O(min(k, n/2)) space.

pub struct Solution;

impl Solution {
    pub fn max_profit(k: i32, prices: Vec<i32>) -> i32 {
        let n = prices.len();
        if n < 2 || k <= 0 {
            return 0;
        }
        let k = (k as usize).min(n / 2);
        let neg = i32::MIN / 2;
        let mut hold = vec![neg; k + 1];
        let mut cash = vec![0; k + 1];
        for &p in &prices {
            for j in (1..=k).rev() {
                cash[j] = cash[j].max(hold[j] + p);
                hold[j] = hold[j].max(cash[j - 1] - p);
            }
        }
        cash[k]
    }
}

#[cfg(test)]
mod tests {
    use super::Solution;

    #[test]
    fn examples() {
        assert_eq!(Solution::max_profit(2, vec![2, 4, 1]), 2);
        assert_eq!(
            Solution::max_profit(2, vec![3, 2, 6, 5, 0, 3]),
            7
        );
    }

    #[test]
    fn edge_cases() {
        assert_eq!(Solution::max_profit(0, vec![1, 2, 3]), 0);
        assert_eq!(Solution::max_profit(2, vec![1]), 0);
        assert_eq!(Solution::max_profit(0, vec![]), 0);
        assert_eq!(Solution::max_profit(1, vec![7, 6, 4, 3, 1]), 0);
        assert_eq!(Solution::max_profit(100, vec![1, 2, 3, 4, 5]), 4);
        assert_eq!(
            Solution::max_profit(1, vec![3, 3, 5, 0, 0, 3, 1, 4]),
            4
        );
    }
}
