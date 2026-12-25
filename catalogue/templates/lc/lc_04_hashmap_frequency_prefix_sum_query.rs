//! LC-04: HashMap Frequency & Prefix-Sum Query Engine.
//!
//! Pure-`std` frequency hashing, consecutive sequence lookup, and 1D/2D
//! prefix-sum queries.

/// Group anagrams together. Each inner group and the outer list are sorted
/// lexicographically for deterministic output.
pub fn group_anagrams(words: &[&str]) -> Vec<Vec<String>> {
    let _ = words;
    todo!()
}

/// Count the number of contiguous subarrays whose elements sum to `k`.
pub fn subarray_sum_equals_k(nums: &[i64], k: i64) -> usize {
    let _ = (nums, k);
    todo!()
}

/// Return the length of the longest sequence of consecutive integers present
/// in `nums` (regardless of order or duplicates).
pub fn longest_consecutive_sequence(nums: &[i64]) -> usize {
    let _ = nums;
    todo!()
}

/// Immutable 2D prefix-sum matrix answering inclusive rectangle sums in O(1).
pub struct NumMatrix2D {
    prefix: Vec<Vec<i64>>,
}

impl NumMatrix2D {
    /// Precompute prefix sums for a rectangular matrix.
    pub fn new(matrix: &[Vec<i64>]) -> Self {
        let _ = matrix;
        todo!()
    }

    /// Return the sum over inclusive rows `r1..=r2` and columns `c1..=c2`.
    pub fn sum_region(&self, r1: usize, c1: usize, r2: usize, c2: usize) -> i64 {
        let _ = &self.prefix;
        let _ = (r1, c1, r2, c2);
        todo!()
    }
}
