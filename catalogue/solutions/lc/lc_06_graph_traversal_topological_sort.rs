//! LC-06: Graph Traversal, Topological Sort & Bipartite Checker.

use std::collections::VecDeque;

pub fn kahn_toposort(n: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut adj = vec![Vec::new(); n];
    let mut indeg = vec![0usize; n];
    for &(u, v) in edges {
        adj[u].push(v);
        indeg[v] += 1;
    }
    let mut q: VecDeque<usize> = indeg
        .iter()
        .enumerate()
        .filter_map(|(i, &d)| (d == 0).then_some(i))
        .collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }
    (order.len() == n).then_some(order)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Unvisited,
    Visiting,
    Visited,
}

pub fn has_directed_cycle(n: usize, edges: &[(usize, usize)]) -> bool {
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in edges {
        adj[u].push(v);
    }
    let mut state = vec![Color::Unvisited; n];
    let mut stack: Vec<(usize, usize)> = Vec::new();
    for start in 0..n {
        if state[start] != Color::Unvisited {
            continue;
        }
        state[start] = Color::Visiting;
        stack.push((start, 0));
        while let Some((u, next_idx)) = stack.pop() {
            if next_idx < adj[u].len() {
                stack.push((u, next_idx + 1));
                let v = adj[u][next_idx];
                match state[v] {
                    Color::Visiting => return true,
                    Color::Unvisited => {
                        state[v] = Color::Visiting;
                        stack.push((v, 0));
                    }
                    Color::Visited => {}
                }
            } else {
                state[u] = Color::Visited;
            }
        }
    }
    false
}

pub fn bipartite_coloring(n: usize, edges: &[(usize, usize)]) -> Option<Vec<u8>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut color = vec![u8::MAX; n];
    let mut q = VecDeque::new();
    for start in 0..n {
        if color[start] != u8::MAX {
            continue;
        }
        color[start] = 0;
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            let next_c = color[u] ^ 1;
            for &v in &adj[u] {
                if color[v] == u8::MAX {
                    color[v] = next_c;
                    q.push_back(v);
                } else if color[v] == color[u] {
                    return None;
                }
            }
        }
    }
    Some(color)
}

pub fn bfs_shortest_distances(
    n: usize,
    edges: &[(usize, usize)],
    src: usize,
) -> Vec<Option<usize>> {
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut dist = vec![None; n];
    if src >= n {
        return dist;
    }
    dist[src] = Some(0);
    let mut q = VecDeque::new();
    q.push_back(src);
    while let Some(u) = q.pop_front() {
        let d = dist[u].unwrap() + 1;
        for &v in &adj[u] {
            if dist[v].is_none() {
                dist[v] = Some(d);
                q.push_back(v);
            }
        }
    }
    dist
}
