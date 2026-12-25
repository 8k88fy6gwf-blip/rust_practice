//! LC-17: Heavy-Light Decomposition (HLD) Path Queries & LCA.

pub struct Hld {
    n: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    head: Vec<usize>,
    pos: Vec<usize>,
    seg: Vec<i64>,
}

impl Hld {
    pub fn new(values: &[i64], edges: &[(usize, usize)]) -> Self {
        let n = values.len();
        if n == 0 {
            return Self {
                n: 0,
                parent: Vec::new(),
                depth: Vec::new(),
                head: Vec::new(),
                pos: Vec::new(),
                seg: Vec::new(),
            };
        }

        let mut adj = vec![Vec::new(); n];
        for &(u, v) in edges {
            adj[u].push(v);
            adj[v].push(u);
        }

        let mut parent = vec![usize::MAX; n];
        let mut depth = vec![0usize; n];
        let mut order = Vec::with_capacity(n);
        order.push(0);
        parent[0] = 0;
        let mut idx = 0;
        while idx < order.len() {
            let u = order[idx];
            idx += 1;
            for &v in &adj[u] {
                if v != parent[u] {
                    parent[v] = u;
                    depth[v] = depth[u] + 1;
                    order.push(v);
                }
            }
        }

        let mut size = vec![1usize; n];
        let mut heavy = vec![usize::MAX; n];
        for &u in order.iter().rev() {
            let mut best_sz = 0usize;
            for &v in &adj[u] {
                if v == parent[u] {
                    continue;
                }
                size[u] += size[v];
                if size[v] > best_sz {
                    best_sz = size[v];
                    heavy[u] = v;
                }
            }
        }

        let mut head = vec![0usize; n];
        let mut pos = vec![0usize; n];
        let mut cur_pos = 0usize;
        // Iterative decomposition pushing light children onto an explicit stack.
        let mut chain_starts = vec![(0usize, 0usize)];
        while let Some((start, h)) = chain_starts.pop() {
            let mut u = start;
            while u != usize::MAX {
                head[u] = h;
                pos[u] = cur_pos;
                cur_pos += 1;
                let hc = heavy[u];
                for &v in &adj[u] {
                    if v != parent[u] && v != hc {
                        chain_starts.push((v, v));
                    }
                }
                u = hc;
            }
        }

        let mut seg = vec![0i64; 2 * n];
        for (u, &val) in values.iter().enumerate() {
            seg[n + pos[u]] = val;
        }
        for i in (1..n).rev() {
            seg[i] = seg[i << 1] + seg[(i << 1) | 1];
        }

        Self {
            n,
            parent,
            depth,
            head,
            pos,
            seg,
        }
    }

    pub fn set_value(&mut self, u: usize, val: i64) {
        let mut i = self.n + self.pos[u];
        self.seg[i] = val;
        while i > 1 {
            i >>= 1;
            self.seg[i] = self.seg[i << 1] + self.seg[(i << 1) | 1];
        }
    }

    pub fn add_value(&mut self, u: usize, delta: i64) {
        let cur = self.seg[self.n + self.pos[u]];
        self.set_value(u, cur + delta);
    }

    fn seg_sum(&self, mut l: usize, mut r: usize) -> i64 {
        l += self.n;
        r += self.n + 1;
        let mut sum = 0i64;
        while l < r {
            if l & 1 == 1 {
                sum += self.seg[l];
                l += 1;
            }
            if r & 1 == 1 {
                r -= 1;
                sum += self.seg[r];
            }
            l >>= 1;
            r >>= 1;
        }
        sum
    }

    pub fn lca(&self, mut u: usize, mut v: usize) -> usize {
        while self.head[u] != self.head[v] {
            if self.depth[self.head[u]] < self.depth[self.head[v]] {
                std::mem::swap(&mut u, &mut v);
            }
            u = self.parent[self.head[u]];
        }
        if self.depth[u] < self.depth[v] {
            u
        } else {
            v
        }
    }

    pub fn path_sum(&self, mut u: usize, mut v: usize) -> i64 {
        let mut sum = 0i64;
        while self.head[u] != self.head[v] {
            if self.depth[self.head[u]] < self.depth[self.head[v]] {
                std::mem::swap(&mut u, &mut v);
            }
            sum += self.seg_sum(self.pos[self.head[u]], self.pos[u]);
            u = self.parent[self.head[u]];
        }
        if self.depth[u] > self.depth[v] {
            std::mem::swap(&mut u, &mut v);
        }
        sum + self.seg_sum(self.pos[u], self.pos[v])
    }
}
