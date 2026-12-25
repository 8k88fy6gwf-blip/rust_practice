//! Project 106: Fault-Tolerant Quantum Circuit Simulator & Surface-Code QEC Decoder
//!
//! Pure-`std` 2D planar surface-code Union-Find syndrome decoder using
//! iterative odd-cluster growth and spanning-tree peeling to recover flipped edges.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// A lattice coordinate `(row, col)` on the syndrome stabilizer grid.
pub type Coord = (usize, usize);

/// An edge between two neighboring stabilizer sites representing a data qubit.
pub type Edge = (Coord, Coord);

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    parity: Vec<u8>,
    frontier: Vec<Vec<usize>>,
}

impl UnionFind {
    fn new(n: usize, defects: &[usize], adj: &[Vec<usize>]) -> Self {
        let mut parity = vec![0u8; n];
        let mut frontier = vec![Vec::new(); n];
        for &d in defects {
            parity[d] ^= 1;
            frontier[d].extend(adj[d].iter().copied());
        }
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            parity,
            frontier,
        }
    }

    fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            let p = self.parent[x];
            self.parent[x] = self.parent[p];
            x = p;
        }
        x
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.parity[ra] ^= self.parity[rb];
        let fb = std::mem::take(&mut self.frontier[rb]);
        self.frontier[ra].extend(fb);
        true
    }
}

/// Disjoint-set (Union-Find) decoder for a `rows x cols` stabilizer grid.
pub struct SurfaceCodeDecoder {
    rows: usize,
    cols: usize,
}

impl SurfaceCodeDecoder {
    pub fn new(rows: usize, cols: usize) -> Self {
        Self { rows, cols }
    }

    fn idx(&self, r: usize, c: usize) -> usize {
        r * self.cols + c
    }

    fn coord(&self, id: usize) -> Coord {
        (id / self.cols, id % self.cols)
    }

    fn neighbors(&self, id: usize) -> Vec<usize> {
        let (r, c) = self.coord(id);
        let mut out = Vec::with_capacity(4);
        if r > 0 {
            out.push(self.idx(r - 1, c));
        }
        if r + 1 < self.rows {
            out.push(self.idx(r + 1, c));
        }
        if c > 0 {
            out.push(self.idx(r, c - 1));
        }
        if c + 1 < self.cols {
            out.push(self.idx(r, c + 1));
        }
        out
    }

    /// Grows odd-parity syndrome clusters with Union-Find until every cluster
    /// has even parity, then peels a spanning forest to return flipped edges.
    pub fn decode(&self, syndromes: &[Coord]) -> Vec<Edge> {
        let n = self.rows * self.cols;
        if n == 0 || syndromes.is_empty() {
            return Vec::new();
        }
        let mut defect_flag = vec![0u8; n];
        let mut unique_defects = Vec::new();
        for &(r, c) in syndromes {
            if r < self.rows && c < self.cols {
                let id = self.idx(r, c);
                defect_flag[id] ^= 1;
            }
        }
        for (id, &f) in defect_flag.iter().enumerate() {
            if f == 1 {
                unique_defects.push(id);
            }
        }
        if unique_defects.len() % 2 != 0 {
            return Vec::new();
        }

        let adj: Vec<Vec<usize>> = (0..n).map(|i| self.neighbors(i)).collect();
        let mut uf = UnionFind::new(n, &unique_defects, &adj);
        let mut active = vec![false; n];
        for &d in &unique_defects {
            active[d] = true;
        }
        let mut tree_adj = vec![Vec::new(); n];

        // Grow odd clusters until all clusters reach even parity.
        loop {
            let mut odd_roots = Vec::new();
            let mut seen = BTreeSet::new();
            for i in 0..n {
                if active[i] {
                    let r = uf.find(i);
                    if uf.parity[r] == 1 && seen.insert(r) {
                        odd_roots.push(r);
                    }
                }
            }
            if odd_roots.is_empty() {
                break;
            }

            let mut progressed = false;
            for root in odd_roots {
                let cur_root = uf.find(root);
                if uf.parity[cur_root] == 0 {
                    continue;
                }
                let batch = std::mem::take(&mut uf.frontier[cur_root]);
                let mut next_frontier = Vec::new();
                for v in batch {
                    // Find an active neighbor of v already in cur_root.
                    let anchor = adj[v]
                        .iter()
                        .copied()
                        .find(|&nb| active[nb] && uf.find(nb) == uf.find(cur_root));
                    if let Some(u) = anchor {
                        if !active[v] {
                            active[v] = true;
                            progressed = true;
                            uf.union(u, v);
                            tree_adj[u].push(v);
                            tree_adj[v].push(u);
                            next_frontier.extend(adj[v].iter().copied());
                        } else if uf.union(u, v) {
                            progressed = true;
                            tree_adj[u].push(v);
                            tree_adj[v].push(u);
                        }
                    } else {
                        next_frontier.push(v);
                    }
                }
                let new_root = uf.find(cur_root);
                uf.frontier[new_root].extend(next_frontier);
            }
            if !progressed {
                break;
            }
        }

        // Peel each connected component spanning tree to cancel all odd defects.
        let mut visited = vec![false; n];
        let mut flipped = Vec::new();
        for start in 0..n {
            if !active[start] || visited[start] {
                continue;
            }
            let mut order = Vec::new();
            let mut parent = vec![usize::MAX; n];
            let mut queue = VecDeque::new();
            visited[start] = true;
            queue.push_back(start);
            while let Some(u) = queue.pop_front() {
                order.push(u);
                for &v in &tree_adj[u] {
                    if !visited[v] {
                        visited[v] = true;
                        parent[v] = u;
                        queue.push_back(v);
                    }
                }
            }
            for &u in order.iter().rev() {
                let p = parent[u];
                if p != usize::MAX && defect_flag[u] == 1 {
                    defect_flag[u] ^= 1;
                    defect_flag[p] ^= 1;
                    let (a, b) = (self.coord(u), self.coord(p));
                    flipped.push(if a <= b { (a, b) } else { (b, a) });
                }
            }
        }
        flipped
    }
}

/// Computes the residual syndrome defects produced by flipping `edges` (mod 2).
pub fn residual_syndromes(initial: &[Coord], edges: &[Edge]) -> Vec<Coord> {
    let mut counts: BTreeMap<Coord, u8> = BTreeMap::new();
    for &c in initial {
        *counts.entry(c).or_insert(0) ^= 1;
    }
    for &(u, v) in edges {
        *counts.entry(u).or_insert(0) ^= 1;
        *counts.entry(v).or_insert(0) ^= 1;
    }
    counts
        .into_iter()
        .filter_map(|(c, p)| if p == 1 { Some(c) } else { None })
        .collect()
}
