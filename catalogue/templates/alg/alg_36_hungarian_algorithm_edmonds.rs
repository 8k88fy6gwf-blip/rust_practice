//! ALG-36: Hungarian Algorithm & Edmonds' Blossom.
//!
//! Pure-`std` `O(n^3)` Kuhn-Munkres (Hungarian) solver for minimum-cost
//! bipartite assignment over rectangular or square cost matrices.

/// Solve the minimum-cost assignment problem for an `rows × cols` matrix
/// (`rows <= cols`).
///
/// Returns `(min_total_cost, assignment)` where `assignment[r]` is the chosen
/// distinct column index for row `r`.
pub fn hungarian(costs: &[Vec<i64>]) -> (i64, Vec<usize>) {
    let _ = costs;
    todo!()
}
