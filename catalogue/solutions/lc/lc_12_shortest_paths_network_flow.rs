//! LC-12: Shortest Paths & Network Flow (Dijkstra & Dinic).

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

pub fn dijkstra(n: usize, edges: &[(usize, usize, u64)], src: usize) -> Vec<Option<u64>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        adj[u].push((v, w));
    }
    let mut dist = vec![None; n];
    if src >= n {
        return dist;
    }
    dist[src] = Some(0);
    let mut pq: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    pq.push(Reverse((0, src)));
    while let Some(Reverse((d, u))) = pq.pop() {
        if dist[u] != Some(d) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d.saturating_add(w);
            if dist[v].is_none_or(|cur| nd < cur) {
                dist[v] = Some(nd);
                pq.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

#[derive(Clone)]
struct FlowEdge {
    to: usize,
    rev: usize,
    cap: i64,
}

pub struct Dinic {
    graph: Vec<Vec<FlowEdge>>,
    level: Vec<i32>,
    iter: Vec<usize>,
}

impl Dinic {
    pub fn new(n: usize) -> Self {
        Self {
            graph: vec![Vec::new(); n],
            level: vec![-1; n],
            iter: vec![0; n],
        }
    }

    pub fn add_edge(&mut self, from: usize, to: usize, cap: i64) {
        assert!(cap >= 0, "edge capacity must be non-negative");
        let fwd_rev = self.graph[to].len();
        let bwd_rev = self.graph[from].len();
        self.graph[from].push(FlowEdge {
            to,
            rev: fwd_rev,
            cap,
        });
        self.graph[to].push(FlowEdge {
            to: from,
            rev: bwd_rev,
            cap: 0,
        });
    }

    fn bfs(&mut self, s: usize, t: usize) -> bool {
        self.level.fill(-1);
        let mut q = VecDeque::new();
        self.level[s] = 0;
        q.push_back(s);
        while let Some(v) = q.pop_front() {
            for e in &self.graph[v] {
                if e.cap > 0 && self.level[e.to] < 0 {
                    self.level[e.to] = self.level[v] + 1;
                    q.push_back(e.to);
                }
            }
        }
        self.level[t] >= 0
    }

    fn dfs(&mut self, v: usize, t: usize, pushed: i64) -> i64 {
        if v == t || pushed == 0 {
            return pushed;
        }
        let len = self.graph[v].len();
        while self.iter[v] < len {
            let idx = self.iter[v];
            let (to, rev, cap) = {
                let e = &self.graph[v][idx];
                (e.to, e.rev, e.cap)
            };
            if cap > 0 && self.level[v] < self.level[to] {
                let d = self.dfs(to, t, pushed.min(cap));
                if d > 0 {
                    self.graph[v][idx].cap -= d;
                    self.graph[to][rev].cap += d;
                    return d;
                }
            }
            self.iter[v] += 1;
        }
        0
    }

    pub fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        let mut flow = 0i64;
        while self.bfs(s, t) {
            self.iter.fill(0);
            loop {
                let pushed = self.dfs(s, t, i64::MAX);
                if pushed == 0 {
                    break;
                }
                flow += pushed;
            }
        }
        flow
    }
}
