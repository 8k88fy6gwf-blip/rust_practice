//! LeetCode 685. Redundant Connection II (Hard)
//!
//! Add one extra edge to a rooted tree: either some node gains a second parent,
//! or the extra edge creates a directed cycle (no node has two parents).
//! - If a node has two parents (earlier edge e1, later edge e2), try removing e2;
//!   if the remaining edges are acyclic, return e2, otherwise return e1.
//! - Otherwise, scan edges with a DSU; the first edge closing an undirected cycle
//!   is the redundant one.
//! Time O(n α(n)), space O(n).

pub struct Solution;

struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Dsu {
    fn new(n: usize) -> Self {
        Dsu {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            self.parent[ra] = rb;
            self.size[rb] += self.size[ra];
        } else {
            self.parent[rb] = ra;
            self.size[ra] += self.size[rb];
        }
        true
    }
}

impl Solution {
    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        let n = edges.len();
        let mut first_in = vec![usize::MAX; n + 1];
        let mut cand1: Option<usize> = None;
        let mut cand2: Option<usize> = None;

        for (idx, e) in edges.iter().enumerate() {
            let v = e[1] as usize;
            if first_in[v] == usize::MAX {
                first_in[v] = idx;
            } else {
                cand1 = Some(first_in[v]);
                cand2 = Some(idx);
                break;
            }
        }

        let mut dsu = Dsu::new(n + 1);
        if let (Some(e1), Some(e2)) = (cand1, cand2) {
            // Remove the later of the two incoming edges to the duplicate-parent node.
            for (idx, e) in edges.iter().enumerate() {
                if idx == e2 {
                    continue;
                }
                if !dsu.union(e[0] as usize, e[1] as usize) {
                    // Removing e2 still leaves a cycle, so e1 must go instead.
                    return edges[e1].clone();
                }
            }
            return edges[e2].clone();
        }

        // No node with two parents: find the edge that closes a cycle.
        for e in &edges {
            if !dsu.union(e[0] as usize, e[1] as usize) {
                return e.clone();
            }
        }
        edges[n - 1].clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn examples() {
        let edges = vec![vec![1, 2], vec![1, 3], vec![2, 3]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![2, 3]);

        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 4], vec![4, 1], vec![1, 5]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![4, 1]);
    }

    #[test]
    fn edge_cases() {
        // Node 1 has two parents (3 and 4); removing [4,1] leaves the cycle 1->2->3->1,
        // so [3,1] is redundant.
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 1], vec![4, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![3, 1]);

        // Simple 2-cycle plus an extra node.
        let edges = vec![vec![1, 2], vec![2, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![2, 1]);

        // Root gets a second incoming edge (root loses root status); cycle-free.
        let edges = vec![vec![1, 2], vec![2, 3], vec![3, 1]];
        assert_eq!(Solution::find_redundant_connection(edges), vec![3, 1]);
    }
}
