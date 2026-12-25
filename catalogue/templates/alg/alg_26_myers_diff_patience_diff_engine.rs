//! ALG-26: Myers Diff & Patience Diff Engine.
//!
//! Pure-`std` implementation of Eugene Myers' `O(ND)` shortest edit script
//! algorithm over generic slices.

/// A single edit operation transforming sequence `a` into sequence `b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edit<T> {
    Equal(T),
    Delete(T),
    Insert(T),
}

/// Compute a shortest edit script transforming `a` into `b` using Myers'
/// greedy diagonal search (`O(ND)` time).
pub fn myers_diff<'a, T: Eq>(a: &'a [T], b: &'a [T]) -> Vec<Edit<&'a T>> {
    let _ = (a, b);
    todo!()
}

/// Return the minimum edit distance (number of insertions + deletions) between
/// `a` and `b`.
pub fn edit_distance<T: Eq>(a: &[T], b: &[T]) -> usize {
    let _ = (a, b);
    todo!()
}

/// Reconstruct the target sequence from an edit script produced by `myers_diff`.
pub fn apply_diff<T: Clone>(script: &[Edit<&T>]) -> Vec<T> {
    let _ = script;
    todo!()
}

/// Compute a line-by-line Myers diff over two strings.
pub fn diff_lines<'a>(old: &'a str, new: &'a str) -> Vec<Edit<&'a str>> {
    let _ = (old, new);
    todo!()
}
