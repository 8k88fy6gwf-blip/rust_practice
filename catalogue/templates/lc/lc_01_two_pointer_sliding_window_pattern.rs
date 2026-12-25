//! LC-01: Two-Pointer & Sliding-Window Pattern Toolkit.
//!
//! Pure-`std` linear-time slice and string algorithms using converging pointers
//! and variable-size sliding windows.

/// Return indices `(i, j)` with `i < j` such that `nums[i] + nums[j] == target`
/// in a slice sorted in non-decreasing order, or `None` if no pair exists.
pub fn two_sum_sorted(nums: &[i64], target: i64) -> Option<(usize, usize)> {
    let _ = (nums, target);
    todo!()
}

/// Return the length (in Unicode scalar values) of the longest substring
/// without repeating characters.
pub fn longest_unique_substring(s: &str) -> usize {
    let _ = s;
    todo!()
}

/// Return the shortest contiguous slice of `s` containing every character of
/// `t` with at least the same multiplicity, or `None` if no such window exists.
///
/// An empty `t` returns `Some("")`.
pub fn min_window_substring<'a>(s: &'a str, t: &str) -> Option<&'a str> {
    let _ = (s, t);
    todo!()
}

/// Deduplicate a sorted slice in place and return the new logical length `k`
/// such that `nums[..k]` holds the unique elements in sorted order.
pub fn dedup_sorted_in_place(nums: &mut [i64]) -> usize {
    let _ = nums;
    todo!()
}
