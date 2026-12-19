//! LeetCode 1857. Largest Color Value in a Directed Graph (Hard)
//!
//! Topological sort (Kahn) with DP: dp[u][c] is the maximum number of nodes
//! of color c on any path ending at u. A cycle is detected if fewer than n
//! nodes are processed.
//! Time: O((n + e) * 26). Space: O(n * 26 + e).

use std::collections::VecDeque;

pub struct Solution;

impl Solution {
    pub fn largest_path_value(colors: String, edges: Vec<Vec<i32>>) -> i32 {
        let n = colors.len();
        if n == 0 {
            return 0;
        }
        let color: Vec<usize> = colors.bytes().map(|b| (b - b'a') as usize).collect();

        let mut adj = vec![Vec::new(); n];
        let mut indegree = vec![0usize; n];
        for e in &edges {
            let u = e[0] as usize;
            let v = e[1] as usize;
            adj[u].push(v);
            indegree[v] += 1;
        }

        let mut dp = vec![[0i32; 26]; n];
        let mut queue = VecDeque::new();
        for u in 0..n {
            if indegree[u] == 0 {
                dp[u][color[u]] = 1;
                queue.push_back(u);
            }
        }

        let mut processed = 0usize;
        let mut answer = 0i32;
        while let Some(u) = queue.pop_front() {
            processed += 1;
            for &val in &dp[u] {
                if val > answer {
                    answer = val;
                }
            }
            for &v in &adj[u] {
                for c in 0..26 {
                    if dp[u][c] > dp[v][c] {
                        dp[v][c] = dp[u][c];
                    }
                }
                indegree[v] -= 1;
                if indegree[v] == 0 {
                    dp[v][color[v]] += 1;
                    queue.push_back(v);
                }
            }
        }

        if processed != n {
            -1
        } else {
            answer
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_1() {
        let colors = "abaca".to_string();
        let edges = vec![vec![0, 1], vec![0, 2], vec![2, 3], vec![3, 4]];
        assert_eq!(Solution::largest_path_value(colors, edges), 3);
    }

    #[test]
    fn example_single_node() {
        assert_eq!(Solution::largest_path_value("a".to_string(), vec![]), 1);
    }

    #[test]
    fn example_cycle_returns_minus_one() {
        let colors = "ab".to_string();
        let edges = vec![vec![0, 1], vec![1, 0]];
        assert_eq!(Solution::largest_path_value(colors, edges), -1);
    }

    #[test]
    fn longer_paths_and_disconnected_nodes() {
        let colors = "aaaca".to_string();
        let edges = vec![vec![0, 1], vec![1, 2], vec![2, 3]];
        // Path 0 -> 1 -> 2 -> 3 has three a's; node 4 is an isolated 'a'.
        assert_eq!(Solution::largest_path_value(colors, edges), 3);

        let colors = "aaa".to_string();
        let edges = vec![vec![0, 1], vec![1, 2]];
        assert_eq!(Solution::largest_path_value(colors, edges), 3);
    }
}
