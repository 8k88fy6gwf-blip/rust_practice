//! LC-14: Bitmask DP & Tree Rerooting Optimizer.
//!
//! Pure-`std` Held-Karp Traveling Salesman DP and O(n) two-pass tree rerooting.

/// Solve the Traveling Salesman Problem (minimum-cost Hamiltonian cycle
/// starting and ending at city `0`) using Held-Karp bitmask DP.
/// Use `u64::MAX` in `dist[i][j]` to indicate no directed edge.
/// Returns `None` if no valid tour exists.
pub fn tsp_min_cost(dist: &[Vec<u64>]) -> Option<u64> {
    let _ = dist;
    todo!()
}

/// Given an undirected tree with `n` vertices (`0..n`) and `n - 1` edges,
/// return `ans` where `ans[i]` is the sum of distances from node `i` to every
/// other node in the tree, computed in O(n) time via two-pass rerooting.
pub fn sum_of_distances_in_tree(n: usize, edges: &[(usize, usize)]) -> Vec<u64> {
    let _ = (n, edges);
    todo!()
}
