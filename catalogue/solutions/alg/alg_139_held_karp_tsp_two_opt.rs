//! Exact Held-Karp traveling-salesman dynamic programming and 2-opt local search.

pub fn tour_length(dist: &[Vec<f64>], order: &[usize]) -> f64 {
    let n = order.len();
    if n < 2 { return 0.0; }
    (0..n).map(|i| dist[order[i]][order[(i + 1) % n]]).sum()
}

pub fn held_karp(dist: &[Vec<f64>]) -> Option<(f64, Vec<usize>)> {
    let n = dist.len();
    if n == 0 { return None; }
    if n == 1 { return Some((0.0, vec![0])); }
    if n > 22 { return None; }
    let full = 1usize << n;
    let inf = f64::INFINITY;
    let mut dp = vec![vec![inf; n]; full];
    let mut parent = vec![vec![usize::MAX; n]; full];
    for j in 1..n {
        dp[1 << j][j] = dist[0][j];
        parent[1 << j][j] = 0;
    }
    for mask in 1..full {
        if mask & 1 != 0 { continue; }
        for j in 1..n {
            if mask & (1 << j) == 0 { continue; }
            let cost = dp[mask][j];
            if !cost.is_finite() { continue; }
            for k in 1..n {
                if mask & (1 << k) != 0 { continue; }
                let next_mask = mask | (1 << k);
                let cand = cost + dist[j][k];
                if cand < dp[next_mask][k] {
                    dp[next_mask][k] = cand;
                    parent[next_mask][k] = j;
                }
            }
        }
    }
    let all = (full - 1) & !1;
    let mut best_cost = inf;
    let mut last = 0usize;
    for j in 1..n {
        let c = dp[all][j] + dist[j][0];
        if c < best_cost { best_cost = c; last = j; }
    }
    if !best_cost.is_finite() { return None; }
    let mut order = Vec::with_capacity(n);
    let mut mask = all;
    let mut cur = last;
    while cur != usize::MAX && cur != 0 {
        order.push(cur);
        let prev = parent[mask][cur];
        mask ^= 1 << cur;
        cur = prev;
    }
    order.push(0);
    order.reverse();
    Some((best_cost, order))
}

/// Improves a tour with 2-opt reversals, keeping vertex 0 at index 0.
pub fn two_opt(dist: &[Vec<f64>], initial: Vec<usize>) -> (f64, Vec<usize>) {
    let n = initial.len();
    if n < 3 { return (tour_length(dist, &initial), initial); }
    let mut order = initial;
    let mut best = tour_length(dist, &order);
    loop {
        let mut improved = false;
        for i in 1..n - 1 {
            for j in i + 1..n {
                let a = order[i - 1];
                let b = order[i];
                let c = order[j];
                let d = order[(j + 1) % n];
                let delta = dist[a][c] + dist[b][d] - dist[a][b] - dist[c][d];
                if delta < -1e-10 {
                    order[i..=j].reverse();
                    best += delta;
                    improved = true;
                }
            }
        }
        if !improved { break; }
    }
    (best, order)
}

pub fn nearest_neighbor_tour(dist: &[Vec<f64>], start: usize) -> Vec<usize> {
    let n = dist.len();
    if n == 0 { return Vec::new(); }
    let mut visited = vec![false; n];
    let mut order = Vec::with_capacity(n);
    let mut cur = start % n;
    visited[cur] = true;
    order.push(cur);
    for _ in 1..n {
        let mut next = 0;
        let mut best = f64::INFINITY;
        for v in 0..n {
            if !visited[v] && dist[cur][v] < best { best = dist[cur][v]; next = v; }
        }
        visited[next] = true;
        cur = next;
        order.push(cur);
    }
    order
}
