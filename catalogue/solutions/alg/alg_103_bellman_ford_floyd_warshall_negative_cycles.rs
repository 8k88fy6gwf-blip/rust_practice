//! Bellman-Ford and Floyd-Warshall shortest paths with negative-cycle detection.

pub const INF: i64 = i64::MAX / 4;

pub fn bellman_ford(n: usize, edges: &[(usize, usize, i64)], source: usize) -> Option<Vec<i64>> {
    assert!(source < n || n == 0);
    let mut dist = vec![INF; n];
    if n == 0 { return Some(dist); }
    dist[source] = 0;
    for _ in 0..n.saturating_sub(1) {
        let mut changed = false;
        for &(u, v, w) in edges {
            if dist[u] != INF && dist[u] + w < dist[v] {
                dist[v] = dist[u] + w;
                changed = true;
            }
        }
        if !changed { break; }
    }
    for &(u, v, w) in edges {
        if dist[u] != INF && dist[u] + w < dist[v] { return None; }
    }
    Some(dist)
}

pub fn floyd_warshall(n: usize, edges: &[(usize, usize, i64)]) -> (Vec<Vec<i64>>, bool) {
    let mut d = vec![vec![INF; n]; n];
    for i in 0..n { d[i][i] = 0; }
    for &(u, v, w) in edges {
        if w < d[u][v] { d[u][v] = w; }
    }
    for k in 0..n {
        for i in 0..n {
            if d[i][k] == INF { continue; }
            for j in 0..n {
                if d[k][j] != INF {
                    let cand = d[i][k].saturating_add(d[k][j]);
                    if cand < d[i][j] { d[i][j] = cand; }
                }
            }
        }
    }
    let neg_cycle = (0..n).any(|i| d[i][i] < 0);
    (d, neg_cycle)
}
