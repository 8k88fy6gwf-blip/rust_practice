//! ALG-04: PageRank & HITS Link-Analysis Engine — Reference Solution.

/// Directed graph stored in Compressed Sparse Row (CSR) format.
#[derive(Debug, Clone)]
pub struct LinkGraph {
    num_nodes: usize,
    row_offsets: Vec<usize>,
    targets: Vec<usize>,
    out_degrees: Vec<usize>,
}

impl LinkGraph {
    pub fn from_edges(num_nodes: usize, edges: &[(usize, usize)]) -> Self {
        let mut out_degrees = vec![0usize; num_nodes];
        for &(u, v) in edges {
            assert!(u < num_nodes && v < num_nodes, "edge node out of bounds");
            out_degrees[u] += 1;
        }
        let mut row_offsets = vec![0usize; num_nodes + 1];
        for i in 0..num_nodes {
            row_offsets[i + 1] = row_offsets[i] + out_degrees[i];
        }
        let mut targets = vec![0usize; edges.len()];
        let mut cursor = row_offsets[..num_nodes].to_vec();
        for &(u, v) in edges {
            targets[cursor[u]] = v;
            cursor[u] += 1;
        }
        Self {
            num_nodes,
            row_offsets,
            targets,
            out_degrees,
        }
    }

    pub fn num_nodes(&self) -> usize {
        self.num_nodes
    }

    pub fn out_degree(&self, node: usize) -> usize {
        self.out_degrees[node]
    }
}

pub fn pagerank(graph: &LinkGraph, damping: f64, max_iter: usize, tol: f64) -> Vec<f64> {
    let n = graph.num_nodes();
    if n == 0 {
        return Vec::new();
    }
    let inv_n = 1.0 / n as f64;
    let teleport = (1.0 - damping) * inv_n;

    let mut rank = vec![inv_n; n];
    let mut next = vec![0.0; n];

    for _ in 0..max_iter {
        let mut dangling_mass = 0.0;
        for u in 0..n {
            if graph.out_degrees[u] == 0 {
                dangling_mass += rank[u];
            }
        }
        let base = teleport + damping * dangling_mass * inv_n;
        next.fill(base);

        for u in 0..n {
            let deg = graph.out_degrees[u];
            if deg > 0 {
                let share = damping * rank[u] / deg as f64;
                let start = graph.row_offsets[u];
                let end = graph.row_offsets[u + 1];
                for &v in &graph.targets[start..end] {
                    next[v] += share;
                }
            }
        }

        let diff: f64 = rank
            .iter()
            .zip(next.iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        std::mem::swap(&mut rank, &mut next);
        if diff < tol {
            break;
        }
    }
    rank
}

fn l2_normalize(v: &mut [f64]) {
    let norm = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    if norm > 0.0 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

pub fn hits(graph: &LinkGraph, max_iter: usize, tol: f64) -> (Vec<f64>, Vec<f64>) {
    let n = graph.num_nodes();
    if n == 0 {
        return (Vec::new(), Vec::new());
    }
    let mut hubs = vec![1.0 / (n as f64).sqrt(); n];
    let mut auth = vec![0.0; n];
    let mut next_hubs = vec![0.0; n];

    for _ in 0..max_iter {
        auth.fill(0.0);
        for u in 0..n {
            let start = graph.row_offsets[u];
            let end = graph.row_offsets[u + 1];
            for &v in &graph.targets[start..end] {
                auth[v] += hubs[u];
            }
        }
        l2_normalize(&mut auth);

        next_hubs.fill(0.0);
        for u in 0..n {
            let start = graph.row_offsets[u];
            let end = graph.row_offsets[u + 1];
            for &v in &graph.targets[start..end] {
                next_hubs[u] += auth[v];
            }
        }
        l2_normalize(&mut next_hubs);

        let diff: f64 = hubs
            .iter()
            .zip(next_hubs.iter())
            .map(|(a, b)| (a - b).abs())
            .sum();
        std::mem::swap(&mut hubs, &mut next_hubs);
        if diff < tol {
            break;
        }
    }
    (hubs, auth)
}
