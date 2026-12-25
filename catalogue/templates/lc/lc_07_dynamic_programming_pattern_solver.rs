//! LC-07: Dynamic Programming Pattern Solver (1D, 2D & Knapsack).
//!
//! Pure-`std` space-optimized DP algorithms.

/// Solve the 0/1 Knapsack problem: maximize total value without exceeding
/// `capacity`, using each item at most once.
pub fn knapsack_01(weights: &[usize], values: &[u64], capacity: usize) -> u64 {
    let _ = (weights, values, capacity);
    todo!()
}

/// Compute the Levenshtein edit distance (insert, delete, substitute) between
/// two UTF-8 strings measured in Unicode scalar values.
pub fn edit_distance(a: &str, b: &str) -> usize {
    let _ = (a, b);
    todo!()
}

/// Return the length of the longest strictly increasing subsequence in
/// O(n log n) time using patience sorting.
pub fn lis_length(nums: &[i64]) -> usize {
    let _ = nums;
    todo!()
}

/// Return the minimum number of coins needed to form `amount` with unlimited
/// supply of each denomination, or `None` if impossible.
pub fn coin_change_min(coins: &[usize], amount: usize) -> Option<usize> {
    let _ = (coins, amount);
    todo!()
}
