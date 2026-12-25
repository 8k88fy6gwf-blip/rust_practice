//! LC-09: Disjoint Set Union (DSU) & Minimum Spanning Tree.

pub struct Dsu {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl Dsu {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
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
        self.components -= 1;
        true
    }

    pub fn same_set(&mut self, a: usize, b: usize) -> bool {
        self.find(a) == self.find(b)
    }

    pub fn component_size(&mut self, x: usize) -> usize {
        let r = self.find(x);
        self.size[r]
    }

    pub fn components(&self) -> usize {
        self.components
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge {
    pub u: usize,
    pub v: usize,
    pub w: i64,
}

pub fn kruskal_mst(n: usize, edges: &[Edge]) -> Option<(i64, Vec<Edge>)> {
    if n <= 1 {
        return Some((0, Vec::new()));
    }
    let mut sorted = edges.to_vec();
    sorted.sort_unstable_by_key(|e| e.w);
    let mut dsu = Dsu::new(n);
    let mut total = 0i64;
    let mut chosen = Vec::with_capacity(n - 1);
    for e in sorted {
        if dsu.union(e.u, e.v) {
            total += e.w;
            chosen.push(e);
            if chosen.len() == n - 1 {
                return Some((total, chosen));
            }
        }
    }
    None
}
