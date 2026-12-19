//! LeetCode 2493. Divide Nodes Into the Maximum Number of Groups (Hard)
//!
//! For every connected component, first check bipartiteness; an odd cycle
//! makes any valid grouping impossible. In a bipartite component, choosing a
//! starting node and grouping by BFS distance layers yields eccentricity + 1
//! groups, and this is optimal. BFS from every node to find the maximum.
//! Time: O(n * (n + e)). Space: O(n + e). (Nodes are 1-indexed.)

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn magnificent_sets(n: i32, edges: Vec<Vec<i32>>) -> i32 {
        let n = n as usize;
        let mut adj = vec![Vec::new(); n + 1];
        for e in &edges {
            let (a, b) = (e[0] as usize, e[1] as usize);
            adj[a].push(b);
            adj[b].push(a);
        }

        let mut color = vec![-1i8; n + 1];
        let mut answer = 0i32;

        for start in 1..=n {
            if color[start] != -1 {
                continue;
            }

            // Color this connected component and verify bipartiteness.
            let mut component = Vec::new();
            let mut queue = VecDeque::new();
            color[start] = 0;
            queue.push_back(start);
            while let Some(u) = queue.pop_front() {
                component.push(u);
                for &v in &adj[u] {
                    if color[v] == -1 {
                        color[v] = color[u] ^ 1;
                        queue.push_back(v);
                    } else if color[v] == color[u] {
                        return -1;
                    }
                }
            }

            // The best layer count for this component is its diameter + 1:
            // max over all sources of the farthest shortest-path distance + 1.
            let mut best = 0i32;
            for &source in &component {
                let mut dist = vec![-1i32; n + 1];
                let mut bfs = VecDeque::new();
                dist[source] = 0;
                bfs.push_back(source);
                let mut farthest = 0;
                while let Some(u) = bfs.pop_front() {
                    let d = dist[u];
                    if d > farthest {
                        farthest = d;
                    }
                    for &v in &adj[u] {
                        if dist[v] == -1 {
                            dist[v] = d + 1;
                            bfs.push_back(v);
                        }
                    }
                }
                best = best.max(farthest + 1);
            }
            answer += best;
        }

        answer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_path() {
        // 1 - 2 - 3: three layers.
        assert_eq!(Solution::magnificent_sets(3, vec![vec![1, 2], vec![2, 3]]), 3);
    }

    #[test]
    fn example_cycle() {
        // Odd cycle: impossible.
        assert_eq!(
            Solution::magnificent_sets(3, vec![vec![1, 2], vec![2, 3], vec![3, 1]]),
            -1
        );
    }

    #[test]
    fn even_cycle() {
        // Square has diameter 2, so three groups.
        assert_eq!(
            Solution::magnificent_sets(
                4,
                vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![4, 1]]
            ),
            3
        );
    }

    #[test]
    fn star() {
        // Center 1 connected to leaves 2, 3, 4: diameter 2, three groups.
        assert_eq!(
            Solution::magnificent_sets(
                4,
                vec![vec![1, 2], vec![1, 3], vec![1, 4]]
            ),
            3
        );
    }

    #[test]
    fn edge_cases() {
        // Single node.
        assert_eq!(Solution::magnificent_sets(1, vec![]), 1);
        // Disconnected: an edge component (2) plus an isolated node (1).
        assert_eq!(Solution::magnificent_sets(3, vec![vec![1, 2]]), 3);
        // Two disjoint edges: 2 + 2.
        assert_eq!(
            Solution::magnificent_sets(4, vec![vec![1, 2], vec![3, 4]]),
            4
        );
    }
}
