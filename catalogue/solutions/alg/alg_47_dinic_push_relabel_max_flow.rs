//! Dinic and push-relabel max-flow algorithms with residual-network min-cut.

use std::collections::VecDeque;

#[derive(Debug, Clone, Copy)]
pub struct FlowEdge { pub from: usize, pub to: usize, pub cap: i64, pub flow: i64 }

#[derive(Debug, Clone)]
pub struct FlowNetwork {
    pub n: usize,
    pub edges: Vec<FlowEdge>,
    adj: Vec<Vec<usize>>,
}

impl FlowNetwork {
    pub fn new(n: usize) -> Self {
        Self { n, edges: Vec::new(), adj: vec![Vec::new(); n] }
    }
    pub fn add_edge(&mut self, u: usize, v: usize, cap: i64) {
        assert!(u < self.n && v < self.n && cap >= 0);
        let i = self.edges.len();
        self.edges.push(FlowEdge { from: u, to: v, cap, flow: 0 });
        self.edges.push(FlowEdge { from: v, to: u, cap: 0, flow: 0 });
        self.adj[u].push(i);
        self.adj[v].push(i + 1);
    }
    pub fn edge_flow(&self, u: usize, v: usize) -> i64 {
        self.edges.iter().filter(|e| e.from == u && e.to == v && e.cap > 0).map(|e| e.flow).sum()
    }
    pub fn flow_value(&self, s: usize) -> i64 {
        self.adj[s].iter().map(|&i| {
            if i % 2 == 0 { self.edges[i].flow } else { -self.edges[i - 1].flow }
        }).sum()
    }
    fn residual(&self, i: usize) -> i64 {
        if i % 2 == 0 { self.edges[i].cap - self.edges[i].flow } else { self.edges[i - 1].flow }
    }
    fn add_residual(&mut self, i: usize, delta: i64) {
        if i % 2 == 0 {
            self.edges[i].flow += delta;
        } else {
            self.edges[i - 1].flow -= delta;
        }
    }

    pub fn max_flow_dinic(&mut self, s: usize, t: usize) -> i64 {
        assert!(s < self.n && t < self.n && s != t);
        let mut total = 0;
        loop {
            let mut level = vec![usize::MAX; self.n];
            level[s] = 0;
            let mut q = VecDeque::new();
            q.push_back(s);
            while let Some(u) = q.pop_front() {
                for &i in &self.adj[u] {
                    let to = self.edges[i].to;
                    if level[to] == usize::MAX && self.residual(i) > 0 {
                        level[to] = level[u] + 1;
                        q.push_back(to);
                    }
                }
            }
            if level[t] == usize::MAX { break; }
            let mut it = vec![0usize; self.n];
            while let Some(pushed) = self.dinic_dfs(s, t, i64::MAX / 4, &level, &mut it) {
                total += pushed;
            }
        }
        total
    }

    fn dinic_dfs(&mut self, u: usize, t: usize, limit: i64, level: &[usize], it: &mut [usize]) -> Option<i64> {
        if u == t { return Some(limit); }
        while it[u] < self.adj[u].len() {
            let i = self.adj[u][it[u]];
            let v = self.edges[i].to;
            let res = self.residual(i);
            if res > 0 && level[v] == level[u] + 1 {
                if let Some(pushed) = self.dinic_dfs(v, t, limit.min(res), level, it) {
                    self.add_residual(i, pushed);
                    return Some(pushed);
                }
            }
            it[u] += 1;
        }
        None
    }

    pub fn max_flow_push_relabel(&mut self, s: usize, t: usize) -> i64 {
        assert!(s < self.n && t < self.n && s != t);
        let mut h = vec![0usize; self.n];
        let mut excess = vec![0i64; self.n];
        h[s] = self.n;
        let adj_s = self.adj[s].clone();
        for i in adj_s {
            let res = self.residual(i);
            if res > 0 {
                let v = self.edges[i].to;
                self.add_residual(i, res);
                excess[v] += res;
                excess[s] -= res;
            }
        }
        let mut q: VecDeque<usize> = (0..self.n).filter(|&v| v != s && v != t && excess[v] > 0).collect();
        let mut in_q = vec![false; self.n];
        for &v in &q { in_q[v] = true; }
        while let Some(u) = q.pop_front() {
            in_q[u] = false;
            while excess[u] > 0 {
                let mut pushed_any = false;
                for idx in 0..self.adj[u].len() {
                    let i = self.adj[u][idx];
                    let v = self.edges[i].to;
                    let res = self.residual(i);
                    if res > 0 && h[u] == h[v] + 1 {
                        let delta = excess[u].min(res);
                        self.add_residual(i, delta);
                        excess[u] -= delta;
                        excess[v] += delta;
                        if v != s && v != t && excess[v] > 0 && !in_q[v] {
                            in_q[v] = true;
                            q.push_back(v);
                        }
                        pushed_any = true;
                        if excess[u] == 0 { break; }
                    }
                }
                if !pushed_any {
                    let mut min_h = usize::MAX;
                    for &i in &self.adj[u] {
                        if self.residual(i) > 0 { min_h = min_h.min(h[self.edges[i].to]); }
                    }
                    h[u] = min_h.saturating_add(1);
                    if h[u] > 2 * self.n { break; }
                }
            }
        }
        excess[t]
    }

    pub fn min_cut_reachable(&self, s: usize) -> Vec<bool> {
        let mut seen = vec![false; self.n];
        let mut stack = vec![s];
        seen[s] = true;
        while let Some(u) = stack.pop() {
            for &i in &self.adj[u] {
                let v = self.edges[i].to;
                if !seen[v] && self.residual(i) > 0 { seen[v] = true; stack.push(v); }
            }
        }
        seen
    }
}
