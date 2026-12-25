//! LC-14: Bitmask DP & Tree Rerooting Optimizer.

pub fn tsp_min_cost(dist: &[Vec<u64>]) -> Option<u64> {
    let n = dist.len();
    if n <= 1 {
        return Some(0);
    }
    let total_masks = 1usize << n;
    let inf = u64::MAX / 2;
    let mut dp = vec![inf; total_masks * n];
    dp[1 * n] = 0;

    for mask in 1..total_masks {
        if mask & 1 == 0 {
            continue;
        }
        for u in 0..n {
            if mask & (1 << u) == 0 {
                continue;
            }
            let cur = dp[mask * n + u];
            if cur >= inf {
                continue;
            }
            for v in 0..n {
                if mask & (1 << v) != 0 || dist[u][v] == u64::MAX {
                    continue;
                }
                let next_mask = mask | (1 << v);
                let cand = cur.saturating_add(dist[u][v]);
                let slot = &mut dp[next_mask * n + v];
                if cand < *slot {
                    *slot = cand;
                }
            }
        }
    }

    let full = total_masks - 1;
    let mut best = inf;
    for u in 1..n {
        if dp[full * n + u] < inf && dist[u][0] != u64::MAX {
            best = best.min(dp[full * n + u].saturating_add(dist[u][0]));
        }
    }
    (best < inf).then_some(best)
}

pub fn sum_of_distances_in_tree(n: usize, edges: &[(usize, usize)]) -> Vec<u64> {
    if n <= 1 {
        return vec![0; n];
    }
    let mut adj = vec![Vec::new(); n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }

    // Build iterative BFS/DFS order rooted at 0.
    let mut parent = vec![usize::MAX; n];
    let mut order = Vec::with_capacity(n);
    order.push(0);
    parent[0] = 0;
    let mut i = 0;
    while i < order.len() {
        let u = order[i];
        i += 1;
        for &v in &adj[u] {
            if v != parent[u] {
                parent[v] = u;
                order.push(v);
            }
        }
    }

    // Pass 1: post-order accumulate subtree sizes and root-0 distance sum.
    let mut subtree = vec![1u64; n];
    let mut ans = vec![0u64; n];
    for &u in order.iter().rev() {
        if u == 0 {
            continue;
        }
        let p = parent[u];
        subtree[p] += subtree[u];
        ans[p] += ans[u] + subtree[u];
    }

    // Pass 2: pre-order reroot from parent to child.
    let n_u64 = n as u64;
    for &u in &order[1..] {
        let p = parent[u];
        ans[u] = ans[p] - subtree[u] + (n_u64 - subtree[u]);
    }

    ans
}
