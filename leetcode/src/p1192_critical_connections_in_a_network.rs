//! LeetCode 1192. Critical Connections in a Network (Hard)
//!
//! Find bridges with iterative Tarjan DFS using edge ids (which also handles
//! parallel edges). An edge (parent, child) is critical exactly when the
//! child's low-link value is greater than the parent's discovery time.
//! Time O(n + E), space O(n + E).

pub struct Solution;

impl Solution {
    pub fn critical_connections(n: i32, connections: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = n as usize;
        if n == 0 {
            return Vec::new();
        }

        let mut adj: Vec<Vec<(usize, usize)>> = vec![Vec::new(); n];
        for (edge_id, edge) in connections.iter().enumerate() {
            let u = edge[0] as usize;
            let v = edge[1] as usize;
            adj[u].push((v, edge_id));
            adj[v].push((u, edge_id));
        }

        let mut tin = vec![usize::MAX; n];
        let mut low = vec![0usize; n];
        let mut parent = vec![usize::MAX; n];
        let mut parent_edge = vec![usize::MAX; n];
        let mut next_index = vec![0usize; n];
        let mut timer = 0usize;
        let mut stack: Vec<usize> = Vec::new();
        let mut critical = Vec::new();

        for root in 0..n {
            if tin[root] != usize::MAX {
                continue;
            }
            tin[root] = timer;
            low[root] = timer;
            timer += 1;
            stack.push(root);

            while let Some(&u) = stack.last() {
                if next_index[u] < adj[u].len() {
                    let (v, edge_id) = adj[u][next_index[u]];
                    next_index[u] += 1;

                    if edge_id == parent_edge[u] {
                        continue;
                    }

                    if tin[v] == usize::MAX {
                        parent[v] = u;
                        parent_edge[v] = edge_id;
                        tin[v] = timer;
                        low[v] = timer;
                        timer += 1;
                        stack.push(v);
                    } else {
                        low[u] = low[u].min(tin[v]);
                    }
                } else {
                    stack.pop();
                    let p = parent[u];
                    if p != usize::MAX {
                        low[p] = low[p].min(low[u]);
                        if low[u] > tin[p] {
                            critical.push(connections[parent_edge[u]].clone());
                        }
                    }
                }
            }
        }

        critical
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn edges(items: &[&[i32]]) -> Vec<Vec<i32>> {
        items.iter().map(|edge| edge.to_vec()).collect()
    }

    fn canonical(mut result: Vec<Vec<i32>>) -> Vec<(i32, i32)> {
        for edge in &mut result {
            if edge[0] > edge[1] {
                edge.swap(0, 1);
            }
        }
        let mut pairs: Vec<(i32, i32)> = result.into_iter().map(|e| (e[0], e[1])).collect();
        pairs.sort_unstable();
        pairs
    }

    #[test]
    fn leetcode_examples() {
        assert_eq!(
            canonical(Solution::critical_connections(
                4,
                edges(&[&[0, 1], &[1, 2], &[2, 0], &[1, 3]])
            )),
            vec![(1, 3)]
        );
        assert_eq!(
            canonical(Solution::critical_connections(2, edges(&[&[0, 1]]))),
            vec![(0, 1)]
        );
    }

    #[test]
    fn cycles_chains_and_parallel_edges() {
        assert!(Solution::critical_connections(
            3,
            edges(&[&[0, 1], &[1, 2], &[2, 0]])
        )
        .is_empty());

        assert_eq!(
            canonical(Solution::critical_connections(
                5,
                edges(&[&[0, 1], &[1, 2], &[2, 3], &[3, 4]])
            )),
            vec![(0, 1), (1, 2), (2, 3), (3, 4)]
        );

        // Parallel edges are not bridges.
        assert!(Solution::critical_connections(
            2,
            edges(&[&[0, 1], &[0, 1]])
        )
        .is_empty());

        assert!(Solution::critical_connections(1, Vec::new()).is_empty());
    }
}
