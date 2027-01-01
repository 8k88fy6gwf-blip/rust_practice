//! Heavy-Light Decomposition path/subtree queries and a splay-based Link-Cut Tree.

#[derive(Debug, Clone)]
pub struct Hld {
    n: usize,
    parent: Vec<usize>,
    depth: Vec<usize>,
    size: Vec<usize>,
    heavy: Vec<Option<usize>>,
    head: Vec<usize>,
    pos: Vec<usize>,
    base: Vec<i64>,
}

impl Hld {
    pub fn new(n: usize, root: usize, edges: &[(usize, usize)], values: &[i64]) -> Self {
        assert_eq!(values.len(), n);
        let mut adj = vec![vec![]; n];
        for &(u, v) in edges { adj[u].push(v); adj[v].push(u); }
        let mut parent = vec![usize::MAX; n];
        let mut depth = vec![0usize; n];
        let mut order = vec![root];
        parent[root] = root;
        let mut idx = 0;
        while idx < order.len() {
            let u = order[idx]; idx += 1;
            for &v in &adj[u] {
                if parent[v] == usize::MAX { parent[v] = u; depth[v] = depth[u] + 1; order.push(v); }
            }
        }
        let mut size = vec![1usize; n];
        let mut heavy = vec![None; n];
        for &u in order.iter().rev() {
            let mut best = 0;
            for &v in &adj[u] {
                if parent[v] == u {
                    size[u] += size[v];
                    if size[v] > best { best = size[v]; heavy[u] = Some(v); }
                }
            }
        }
        let mut head = vec![0usize; n];
        let mut pos = vec![0usize; n];
        let mut cur = 0usize;
        let mut stack = vec![(root, root)];
        while let Some((start, h)) = stack.pop() {
            let mut u = start;
            let mut chain = Vec::new();
            while let Some(v) = Some(u) {
                chain.push(v);
                if let Some(hv) = heavy[v] { u = hv; } else { break; }
            }
            for &v in &chain {
                head[v] = h;
                pos[v] = cur;
                cur += 1;
            }
            for &v in chain.iter().rev() {
                for &w in &adj[v] {
                    if parent[w] == v && Some(w) != heavy[v] { stack.push((w, w)); }
                }
            }
        }
        let mut base = vec![0i64; n];
        for v in 0..n { base[pos[v]] = values[v]; }
        Self { n, parent, depth, size, heavy, head, pos, base }
    }
    pub fn parent(&self, v: usize) -> usize { self.parent[v] }
    pub fn depth(&self, v: usize) -> usize { self.depth[v] }
    pub fn subtree_size(&self, v: usize) -> usize { self.size[v] }
    pub fn position(&self, v: usize) -> usize { self.pos[v] }
    pub fn head(&self, v: usize) -> usize { self.head[v] }

    pub fn lca(&self, mut a: usize, mut b: usize) -> usize {
        while self.head[a] != self.head[b] {
            if self.depth[self.head[a]] < self.depth[self.head[b]] { std::mem::swap(&mut a, &mut b); }
            a = self.parent[self.head[a]];
        }
        if self.depth[a] < self.depth[b] { a } else { b }
    }

    fn range_op(&self, mut l: usize, mut r: usize, sum: bool) -> i64 {
        let mut acc = if sum { 0 } else { i64::MIN };
        while l <= r {
            if sum { acc += self.base[l]; } else { acc = acc.max(self.base[l]); }
            l += 1;
        }
        acc
    }

    pub fn path_sum(&self, mut u: usize, mut v: usize) -> i64 {
        let mut total = 0;
        while self.head[u] != self.head[v] {
            if self.depth[self.head[u]] < self.depth[self.head[v]] { std::mem::swap(&mut u, &mut v); }
            total += self.range_op(self.pos[self.head[u]], self.pos[u], true);
            u = self.parent[self.head[u]];
        }
        let (l, r) = if self.depth[u] <= self.depth[v] { (self.pos[u], self.pos[v]) } else { (self.pos[v], self.pos[u]) };
        total + self.range_op(l, r, true)
    }

    pub fn path_max(&self, mut u: usize, mut v: usize) -> i64 {
        let mut best = i64::MIN;
        while self.head[u] != self.head[v] {
            if self.depth[self.head[u]] < self.depth[self.head[v]] { std::mem::swap(&mut u, &mut v); }
            best = best.max(self.range_op(self.pos[self.head[u]], self.pos[u], false));
            u = self.parent[self.head[u]];
        }
        let (l, r) = if self.depth[u] <= self.depth[v] { (self.pos[u], self.pos[v]) } else { (self.pos[v], self.pos[u]) };
        best.max(self.range_op(l, r, false))
    }
    pub fn n(&self) -> usize { self.n }
}

const NONE: usize = usize::MAX;

#[derive(Debug, Clone)]
pub struct LinkCutTree {
    ch: Vec<[usize; 2]>,
    parent: Vec<usize>,
    rev: Vec<bool>,
    val: Vec<i64>,
    sum: Vec<i64>,
}

impl LinkCutTree {
    pub fn new(values: &[i64]) -> Self {
        let n = values.len();
        Self { ch: vec![[NONE; 2]; n], parent: vec![NONE; n], rev: vec![false; n], val: values.to_vec(), sum: values.to_vec() }
    }
    fn is_root(&self, x: usize) -> bool {
        let p = self.parent[x];
        p == NONE || (self.ch[p][0] != x && self.ch[p][1] != x)
    }
    fn apply_rev(&mut self, x: usize) {
        if x != NONE {
            self.ch[x].swap(0, 1);
            self.rev[x] ^= true;
        }
    }
    fn push(&mut self, x: usize) {
        if self.rev[x] {
            let l = self.ch[x][0];
            let r = self.ch[x][1];
            self.apply_rev(l);
            self.apply_rev(r);
            self.rev[x] = false;
        }
    }
    fn pull(&mut self, x: usize) {
        self.sum[x] = self.val[x]
            + if self.ch[x][0] != NONE { self.sum[self.ch[x][0]] } else { 0 }
            + if self.ch[x][1] != NONE { self.sum[self.ch[x][1]] } else { 0 };
    }
    fn rotate(&mut self, x: usize) {
        let p = self.parent[x];
        let g = self.parent[p];
        let dir = if self.ch[p][1] == x { 1 } else { 0 };
        let b = self.ch[x][1 - dir];
        if !self.is_root(p) {
            let pdir = if self.ch[g][1] == p { 1 } else { 0 };
            self.ch[g][pdir] = x;
        }
        self.parent[x] = g;
        self.ch[x][1 - dir] = p;
        self.parent[p] = x;
        self.ch[p][dir] = b;
        if b != NONE { self.parent[b] = p; }
        self.pull(p);
        self.pull(x);
    }
    fn splay(&mut self, x: usize) {
        let mut stack = vec![x];
        let mut y = x;
        while !self.is_root(y) { y = self.parent[y]; stack.push(y); }
        for &node in stack.iter().rev() { self.push(node); }
        while !self.is_root(x) {
            let p = self.parent[x];
            let g = self.parent[p];
            if !self.is_root(p) {
                let zigzig = (self.ch[p][0] == x) == (self.ch[g][0] == p);
                if zigzig { self.rotate(p); } else { self.rotate(x); }
            }
            self.rotate(x);
        }
    }
    fn access(&mut self, x: usize) {
        let mut last = NONE;
        let mut y = x;
        while y != NONE {
            self.splay(y);
            self.ch[y][1] = last;
            if last != NONE { self.parent[last] = y; }
            self.pull(y);
            last = y;
            y = self.parent[y];
        }
        self.splay(x);
    }
    pub fn make_root(&mut self, x: usize) { self.access(x); self.apply_rev(x); }
    pub fn find_root(&mut self, mut x: usize) -> usize {
        self.access(x);
        loop {
            self.push(x);
            if self.ch[x][0] == NONE { break; }
            x = self.ch[x][0];
        }
        self.splay(x);
        x
    }
    pub fn connected(&mut self, u: usize, v: usize) -> bool {
        if u == v { return true; }
        self.find_root(u) == self.find_root(v)
    }
    pub fn link(&mut self, u: usize, v: usize) {
        self.make_root(u);
        if self.find_root(v) != u { self.parent[u] = v; }
    }
    pub fn cut(&mut self, u: usize, v: usize) {
        self.make_root(u);
        self.access(v);
        if self.ch[v][0] == u && self.ch[u][1] == NONE {
            self.ch[v][0] = NONE;
            self.parent[u] = NONE;
            self.pull(v);
        }
    }
    pub fn path_sum(&mut self, u: usize, v: usize) -> Option<i64> {
        if !self.connected(u, v) { return None; }
        self.make_root(u);
        self.access(v);
        Some(self.sum[v])
    }
    pub fn set_value(&mut self, x: usize, v: i64) {
        self.access(x);
        self.val[x] = v;
        self.pull(x);
    }
}
