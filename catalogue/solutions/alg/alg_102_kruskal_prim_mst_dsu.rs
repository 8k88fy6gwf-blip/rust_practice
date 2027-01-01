//! Disjoint-set union with path compression, Kruskal and Prim minimum spanning trees.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

#[derive(Debug, Clone)]
pub struct Dsu { parent: Vec<usize>, size: Vec<usize>, pub components: usize }

impl Dsu {
    pub fn new(n: usize) -> Self { Self { parent: (0..n).collect(), size: vec![1; n], components: n } }
    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }
    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let (mut ra, mut rb) = (self.find(a), self.find(b));
        if ra == rb { return false; }
        if self.size[ra] < self.size[rb] { std::mem::swap(&mut ra, &mut rb); }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }
    pub fn connected(&mut self, a: usize, b: usize) -> bool { self.find(a) == self.find(b) }
}

pub fn kruskal(n: usize, edges: &[(usize, usize, i64)]) -> Option<(i64, Vec<(usize, usize, i64)>)> {
    if n == 0 { return Some((0, Vec::new())); }
    let mut es: Vec<(i64, usize, usize)> = edges.iter().map(|&(u, v, w)| (w, u, v)).collect();
    es.sort_unstable();
    let mut dsu = Dsu::new(n);
    let mut total = 0i64;
    let mut chosen = Vec::new();
    for (w, u, v) in es {
        if u != v && dsu.union(u, v) {
            total += w;
            chosen.push((u, v, w));
            if chosen.len() == n - 1 { break; }
        }
    }
    if chosen.len() == n - 1 { Some((total, chosen)) } else { None }
}

pub fn prim(n: usize, edges: &[(usize, usize, i64)]) -> Option<(i64, Vec<(usize, usize, i64)>)> {
    if n == 0 { return Some((0, Vec::new())); }
    let mut adj = vec![Vec::new(); n];
    for &(u, v, w) in edges {
        if u != v { adj[u].push((v, w)); adj[v].push((u, w)); }
    }
    let mut used = vec![false; n];
    let mut heap = BinaryHeap::new();
    used[0] = true;
    for &(v, w) in &adj[0] { heap.push(Reverse((w, 0usize, v))); }
    let mut total = 0i64;
    let mut chosen = Vec::new();
    while let Some(Reverse((w, u, v))) = heap.pop() {
        if used[v] { continue; }
        used[v] = true;
        total += w;
        chosen.push((u, v, w));
        for &(to, wt) in &adj[v] { if !used[to] { heap.push(Reverse((wt, v, to))); } }
    }
    if chosen.len() == n - 1 { Some((total, chosen)) } else { None }
}
