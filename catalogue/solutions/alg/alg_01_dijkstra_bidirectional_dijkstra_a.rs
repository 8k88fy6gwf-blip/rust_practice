//! ALG-01: Dijkstra, Bidirectional Dijkstra & A* Search — Reference Solution.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Directed weighted graph stored in Compressed Sparse Row (CSR) format.
#[derive(Debug, Clone)]
pub struct CsrGraph {
    num_nodes: usize,
    row_offsets: Vec<usize>,
    targets: Vec<usize>,
    weights: Vec<u64>,
    rev_row_offsets: Vec<usize>,
    rev_sources: Vec<usize>,
    rev_weights: Vec<u64>,
}

fn build_csr(num_nodes: usize, edges: impl Iterator<Item = (usize, usize, u64)>) -> (Vec<usize>, Vec<usize>, Vec<u64>) {
    let collected: Vec<(usize, usize, u64)> = edges.collect();
    let mut row_offsets = vec![0usize; num_nodes + 1];
    for &(u, v, _) in &collected {
        assert!(u < num_nodes && v < num_nodes, "edge node out of bounds");
        row_offsets[u + 1] += 1;
    }
    for i in 0..num_nodes {
        row_offsets[i + 1] += row_offsets[i];
    }
    let mut targets = vec![0usize; collected.len()];
    let mut weights = vec![0u64; collected.len()];
    let mut cursor = row_offsets[..num_nodes].to_vec();
    for (u, v, w) in collected {
        let idx = cursor[u];
        targets[idx] = v;
        weights[idx] = w;
        cursor[u] += 1;
    }
    (row_offsets, targets, weights)
}

impl CsrGraph {
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize, u64)]) -> Self {
        let (row_offsets, targets, weights) = build_csr(num_nodes, edges.iter().copied());
        let (rev_row_offsets, rev_sources, rev_weights) =
            build_csr(num_nodes, edges.iter().map(|&(u, v, w)| (v, u, w)));
        Self {
            num_nodes,
            row_offsets,
            targets,
            weights,
            rev_row_offsets,
            rev_sources,
            rev_weights,
        }
    }

    pub fn num_nodes(&self) -> usize {
        self.num_nodes
    }

    pub fn neighbors(&self, node: usize) -> impl Iterator<Item = (usize, u64)> + '_ {
        let start = self.row_offsets[node];
        let end = self.row_offsets[node + 1];
        self.targets[start..end]
            .iter()
            .copied()
            .zip(self.weights[start..end].iter().copied())
    }

    pub fn reverse_neighbors(&self, node: usize) -> impl Iterator<Item = (usize, u64)> + '_ {
        let start = self.rev_row_offsets[node];
        let end = self.rev_row_offsets[node + 1];
        self.rev_sources[start..end]
            .iter()
            .copied()
            .zip(self.rev_weights[start..end].iter().copied())
    }
}

fn reconstruct_path(prev: &[Option<usize>], src: usize, dst: usize) -> Vec<usize> {
    let mut path = Vec::new();
    let mut cur = dst;
    loop {
        path.push(cur);
        if cur == src {
            break;
        }
        cur = prev[cur].expect("path must connect src to dst");
    }
    path.reverse();
    path
}

pub fn dijkstra(graph: &CsrGraph, src: usize, dst: usize) -> Option<(u64, Vec<usize>)> {
    let n = graph.num_nodes();
    if src >= n || dst >= n {
        return None;
    }
    let mut dist = vec![u64::MAX; n];
    let mut prev = vec![None; n];
    let mut heap = BinaryHeap::new();

    dist[src] = 0;
    heap.push(Reverse((0u64, src)));

    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        if u == dst {
            return Some((d, reconstruct_path(&prev, src, dst)));
        }
        for (v, w) in graph.neighbors(u) {
            if let Some(nd) = d.checked_add(w) {
                if nd < dist[v] {
                    dist[v] = nd;
                    prev[v] = Some(u);
                    heap.push(Reverse((nd, v)));
                }
            }
        }
    }
    None
}

pub fn bidirectional_dijkstra(graph: &CsrGraph, src: usize, dst: usize) -> Option<u64> {
    let n = graph.num_nodes();
    if src >= n || dst >= n {
        return None;
    }
    if src == dst {
        return Some(0);
    }

    let mut dist_f = vec![u64::MAX; n];
    let mut dist_b = vec![u64::MAX; n];
    let mut heap_f = BinaryHeap::new();
    let mut heap_b = BinaryHeap::new();

    dist_f[src] = 0;
    dist_b[dst] = 0;
    heap_f.push(Reverse((0u64, src)));
    heap_b.push(Reverse((0u64, dst)));

    let mut best = u64::MAX;

    loop {
        let top_f = heap_f.peek().map(|r| r.0.0);
        let top_b = heap_b.peek().map(|r| r.0.0);

        match (top_f, top_b) {
            (None, _) | (_, None) => break,
            (Some(tf), Some(tb)) if tf.saturating_add(tb) >= best => break,
            (Some(tf), Some(tb)) if tf <= tb => {
                let Reverse((d, u)) = heap_f.pop().unwrap();
                if d > dist_f[u] {
                    continue;
                }
                for (v, w) in graph.neighbors(u) {
                    if let Some(nd) = d.checked_add(w) {
                        if nd < dist_f[v] {
                            dist_f[v] = nd;
                            heap_f.push(Reverse((nd, v)));
                            if dist_b[v] != u64::MAX {
                                best = best.min(nd.saturating_add(dist_b[v]));
                            }
                        }
                    }
                }
            }
            _ => {
                let Reverse((d, u)) = heap_b.pop().unwrap();
                if d > dist_b[u] {
                    continue;
                }
                for (v, w) in graph.reverse_neighbors(u) {
                    if let Some(nd) = d.checked_add(w) {
                        if nd < dist_b[v] {
                            dist_b[v] = nd;
                            heap_b.push(Reverse((nd, v)));
                            if dist_f[v] != u64::MAX {
                                best = best.min(nd.saturating_add(dist_f[v]));
                            }
                        }
                    }
                }
            }
        }
    }

    (best != u64::MAX).then_some(best)
}

pub fn astar<H>(graph: &CsrGraph, src: usize, dst: usize, heuristic: H) -> Option<(u64, Vec<usize>)>
where
    H: Fn(usize) -> u64,
{
    let n = graph.num_nodes();
    if src >= n || dst >= n {
        return None;
    }
    let mut g_score = vec![u64::MAX; n];
    let mut prev = vec![None; n];
    let mut heap = BinaryHeap::new();

    g_score[src] = 0;
    heap.push(Reverse((heuristic(src), 0u64, src)));

    while let Some(Reverse((_f, g, u))) = heap.pop() {
        if g > g_score[u] {
            continue;
        }
        if u == dst {
            return Some((g, reconstruct_path(&prev, src, dst)));
        }
        for (v, w) in graph.neighbors(u) {
            if let Some(ng) = g.checked_add(w) {
                if ng < g_score[v] {
                    g_score[v] = ng;
                    prev[v] = Some(u);
                    let f = ng.saturating_add(heuristic(v));
                    heap.push(Reverse((f, ng, v)));
                }
            }
        }
    }
    None
}
