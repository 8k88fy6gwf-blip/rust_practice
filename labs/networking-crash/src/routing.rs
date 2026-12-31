//! Stage 4 — Routing: longest-prefix-match forwarding and link-state Dijkstra.
//!
//! Routers combine two algorithms:
//! 1. **Forwarding (data plane):** longest-prefix match on a binary trie — more
//!    specific prefixes win, with the default route (`/0`) as a fallback.
//! 2. **Routing (control plane):** shortest-path computation over the topology
//!    with Dijkstra's algorithm (the core of OSPF/IS-IS).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone, Default)]
struct TrieNode {
    children: [Option<usize>; 2],
    next_hop: Option<usize>,
}

/// Binary trie keyed by the 32 bits of a big-endian IPv4 address.
#[derive(Debug, Clone)]
pub struct RouteTrie {
    nodes: Vec<TrieNode>,
}

impl Default for RouteTrie {
    fn default() -> Self {
        Self::new()
    }
}

impl RouteTrie {
    pub fn new() -> Self {
        Self {
            nodes: vec![TrieNode::default()],
        }
    }

    /// Insert a route by raw big-endian `u32` network address and prefix length.
    pub fn insert(&mut self, network: u32, prefix_len: u8, next_hop: usize) {
        assert!(prefix_len <= 32);
        let mut cur = 0usize;
        if prefix_len == 0 {
            self.nodes[0].next_hop = Some(next_hop);
            return;
        }
        for bit_idx in 0..prefix_len {
            let bit = ((network >> (31 - bit_idx)) & 1) as usize;
            let next = match self.nodes[cur].children[bit] {
                Some(n) => n,
                None => {
                    let n = self.nodes.len();
                    self.nodes.push(TrieNode::default());
                    self.nodes[cur].children[bit] = Some(n);
                    n
                }
            };
            cur = next;
        }
        self.nodes[cur].next_hop = Some(next_hop);
    }

    pub fn insert_cidr(&mut self, network: [u8; 4], prefix_len: u8, next_hop: usize) {
        self.insert(u32::from_be_bytes(network), prefix_len, next_hop);
    }

    /// Longest-prefix match for a destination address.
    pub fn lookup(&self, ip: u32) -> Option<usize> {
        let mut cur = 0usize;
        let mut best = self.nodes[0].next_hop;
        for bit_idx in 0..32 {
            let bit = ((ip >> (31 - bit_idx)) & 1) as usize;
            match self.nodes[cur].children[bit] {
                Some(next) => {
                    cur = next;
                    if let Some(nh) = self.nodes[cur].next_hop {
                        best = Some(nh);
                    }
                }
                None => break,
            }
        }
        best
    }

    pub fn lookup_ip(&self, ip: [u8; 4]) -> Option<usize> {
        self.lookup(u32::from_be_bytes(ip))
    }
}

/// Dijkstra shortest paths from `src` over directed weighted edges `(u, v, w)`.
/// Returns `dist[node] = Some(cost)` or `None` when unreachable.
pub fn dijkstra(n: usize, edges: &[(usize, usize, u32)], src: usize) -> Vec<Option<u64>> {
    assert!(src < n, "source node out of range");
    let mut adj: Vec<Vec<(usize, u32)>> = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        assert!(u < n && v < n, "edge endpoint out of range");
        adj[u].push((v, w));
    }
    let mut dist = vec![None::<u64>; n];
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    dist[src] = Some(0);
    heap.push(Reverse((0, src)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u] != Some(d) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w as u64;
            if dist[v].map_or(true, |old| nd < old) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

/// Dijkstra plus path reconstruction for a single source/destination pair.
pub fn shortest_path(
    n: usize,
    edges: &[(usize, usize, u32)],
    src: usize,
    dst: usize,
) -> Option<(u64, Vec<usize>)> {
    assert!(dst < n, "destination node out of range");
    let mut adj: Vec<Vec<(usize, u32)>> = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        assert!(u < n && v < n, "edge endpoint out of range");
        adj[u].push((v, w));
    }
    let mut dist = vec![None::<u64>; n];
    let mut prev = vec![usize::MAX; n];
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    dist[src] = Some(0);
    heap.push(Reverse((0, src)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u] != Some(d) {
            continue;
        }
        if u == dst {
            break;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w as u64;
            if dist[v].map_or(true, |old| nd < old) {
                dist[v] = Some(nd);
                prev[v] = u;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    let cost = dist[dst]?;
    let mut path = vec![dst];
    let mut cur = dst;
    while cur != src {
        let p = prev[cur];
        if p == usize::MAX {
            return None;
        }
        path.push(p);
        cur = p;
    }
    path.reverse();
    Some((cost, path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_prefix_match_prefers_specific_routes() {
        let mut trie = RouteTrie::new();
        trie.insert_cidr([0, 0, 0, 0], 0, 1); // default
        trie.insert_cidr([10, 0, 0, 0], 8, 2);
        trie.insert_cidr([10, 1, 0, 0], 16, 3);
        trie.insert_cidr([10, 1, 2, 3], 32, 4);

        assert_eq!(trie.lookup_ip([8, 8, 8, 8]), Some(1));
        assert_eq!(trie.lookup_ip([10, 9, 9, 9]), Some(2));
        assert_eq!(trie.lookup_ip([10, 1, 9, 9]), Some(3));
        assert_eq!(trie.lookup_ip([10, 1, 2, 3]), Some(4));
        assert_eq!(trie.lookup_ip([10, 1, 2, 4]), Some(3));
    }

    #[test]
    fn trie_without_default_returns_none_for_unknown() {
        let mut trie = RouteTrie::default();
        trie.insert_cidr([192, 168, 0, 0], 16, 7);
        assert_eq!(trie.lookup_ip([192, 168, 5, 5]), Some(7));
        assert_eq!(trie.lookup_ip([192, 169, 0, 1]), None);
        assert_eq!(trie.lookup_ip([10, 0, 0, 1]), None);
        trie.insert_cidr([192, 168, 5, 0], 24, 9);
        assert_eq!(trie.lookup_ip([192, 168, 5, 5]), Some(9));
    }

    #[test]
    fn dijkstra_finds_shortest_distances_and_paths() {
        // 0 --1--> 1 --1--> 2, 0 --5--> 2, 2 --2--> 3, 1 --10--> 3
        let edges = [(0, 1, 1), (1, 2, 1), (0, 2, 5), (2, 3, 2), (1, 3, 10)];
        let dist = dijkstra(4, &edges, 0);
        assert_eq!(dist, vec![Some(0), Some(1), Some(2), Some(4)]);
        let (cost, path) = shortest_path(4, &edges, 0, 3).unwrap();
        assert_eq!(cost, 4);
        assert_eq!(path, vec![0, 1, 2, 3]);
        let (cost2, path2) = shortest_path(4, &edges, 0, 2).unwrap();
        assert_eq!(cost2, 2);
        assert_eq!(path2, vec![0, 1, 2]);
    }

    #[test]
    fn dijkstra_handles_unreachable_nodes_and_self_path() {
        let edges = [(0, 1, 4), (2, 3, 1)];
        let dist = dijkstra(4, &edges, 0);
        assert_eq!(dist, vec![Some(0), Some(4), None, None]);
        assert_eq!(shortest_path(4, &edges, 0, 3), None);
        assert_eq!(shortest_path(4, &edges, 0, 0), Some((0, vec![0])));
    }
}
