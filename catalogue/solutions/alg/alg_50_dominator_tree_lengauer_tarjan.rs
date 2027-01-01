//! Immediate dominators via the iterative Cooper-Harvey-Kennedy algorithm
//! (equivalent to Lengauer-Tarjan results) plus dominance frontiers.

#[derive(Debug, Clone)]
pub struct DominatorTree {
    n: usize,
    root: usize,
    idom: Vec<Option<usize>>,
    reachable: Vec<bool>,
}

impl DominatorTree {
    pub fn new(n: usize, edges: &[(usize, usize)], root: usize) -> Self {
        assert!(n > 0 && root < n);
        let mut adj = vec![vec![]; n];
        let mut pred = vec![vec![]; n];
        for &(u, v) in edges {
            assert!(u < n && v < n);
            adj[u].push(v);
            pred[v].push(u);
        }
        let mut visited = vec![false; n];
        let mut post = Vec::new();
        fn dfs(u: usize, adj: &[Vec<usize>], vis: &mut [bool], post: &mut Vec<usize>) {
            vis[u] = true;
            for &v in &adj[u] { if !vis[v] { dfs(v, adj, vis, post); } }
            post.push(u);
        }
        dfs(root, &adj, &mut visited, &mut post);
        let rpo: Vec<usize> = post.into_iter().rev().collect();
        let mut order = vec![usize::MAX; n];
        for (i, &v) in rpo.iter().enumerate() { order[v] = i; }
        let mut idom = vec![None; n];
        idom[root] = Some(root);
        let mut changed = true;
        while changed {
            changed = false;
            for &v in rpo.iter().skip(1) {
                let mut new_idom: Option<usize> = None;
                for &p in &pred[v] {
                    if idom[p].is_some() {
                        new_idom = Some(match new_idom {
                            None => p,
                            Some(cur) => intersect(p, cur, &idom, &order),
                        });
                    }
                }
                if let Some(cand) = new_idom {
                    if idom[v] != Some(cand) { idom[v] = Some(cand); changed = true; }
                }
            }
        }
        Self { n, root, idom, reachable: visited }
    }

    pub fn immediate_dominator(&self, v: usize) -> Option<usize> {
        assert!(v < self.n);
        self.idom[v]
    }
    pub fn is_reachable(&self, v: usize) -> bool { self.reachable[v] }
    pub fn idom_vec(&self) -> Vec<Option<usize>> { self.idom.clone() }

    pub fn dominates(&self, a: usize, b: usize) -> bool {
        if !self.reachable[b] { return false; }
        let mut cur = Some(b);
        while let Some(x) = cur {
            if x == a { return true; }
            if x == self.root { break; }
            cur = self.idom[x];
        }
        false
    }

    pub fn dominators(&self, b: usize) -> Vec<usize> {
        if !self.reachable[b] { return Vec::new(); }
        let mut out = Vec::new();
        let mut cur = Some(b);
        while let Some(x) = cur {
            out.push(x);
            if x == self.root { break; }
            cur = self.idom[x];
        }
        out.reverse();
        out
    }

    pub fn dominance_frontier(&self, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
        let mut df = vec![Vec::new(); self.n];
        for &(u, v) in edges {
            if !self.reachable[u] || !self.reachable[v] { continue; }
            if self.idom[v] == Some(u) { continue; }
            let mut runner = Some(u);
            while let Some(r) = runner {
                if r == self.idom[v].unwrap_or(r) { break; }
                if !df[r].contains(&v) { df[r].push(v); }
                runner = self.idom[r];
                if r == self.root { break; }
            }
        }
        for list in &mut df { list.sort_unstable(); }
        df
    }
}

fn intersect(mut a: usize, mut b: usize, idom: &[Option<usize>], order: &[usize]) -> usize {
    while a != b {
        while order[a] > order[b] { a = idom[a].unwrap_or(a); }
        while order[b] > order[a] { b = idom[b].unwrap_or(b); }
    }
    a
}
