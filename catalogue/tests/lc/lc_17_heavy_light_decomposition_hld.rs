#[test]
fn hld_path_sum_lca_and_updates() {
    let values = [1, 2, 3, 4, 5, 6, 7, 8];
    let edges = [
        (0, 1),
        (0, 2),
        (1, 3),
        (1, 4),
        (2, 5),
        (4, 6),
        (4, 7),
    ];
    let mut hld = Hld::new(&values, &edges);
    assert_eq!(hld.lca(6, 7), 4);
    assert_eq!(hld.lca(6, 5), 0);
    assert_eq!(hld.path_sum(6, 5), 7 + 5 + 2 + 1 + 3 + 6);
    assert_eq!(hld.path_sum(3, 7), 4 + 2 + 5 + 8);

    hld.set_value(1, 100);
    assert_eq!(hld.path_sum(3, 7), 4 + 100 + 5 + 8);
    hld.add_value(4, -5);
    assert_eq!(hld.path_sum(6, 5), 7 + 0 + 100 + 1 + 3 + 6);
}

#[test]
fn hld_deep_chain_no_overflow() {
    let n = 2000usize;
    let values: Vec<i64> = vec![1; n];
    let edges: Vec<(usize, usize)> = (0..n - 1).map(|i| (i, i + 1)).collect();
    let mut hld = Hld::new(&values, &edges);
    assert_eq!(hld.path_sum(0, n - 1), n as i64);
    hld.set_value(1000, 10);
    assert_eq!(hld.path_sum(500, 1500), 1001 + 9);
    assert_eq!(hld.lca(1200, 1999), 1200);
}

#[test]
fn hld_matches_bfs_oracle_and_single_node() {
    use std::collections::VecDeque;

    let single = Hld::new(&[42], &[]);
    assert_eq!(single.path_sum(0, 0), 42);
    assert_eq!(single.lca(0, 0), 0);

    let edges = [(0, 1), (0, 2), (1, 3), (2, 4), (2, 5), (4, 6), (5, 7), (6, 8)];
    let mut vals = vec![3, -1, 4, 1, 5, -9, 2, 6, 5];
    let mut adj = vec![Vec::new(); vals.len()];
    for &(u, v) in &edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    let mut hld = Hld::new(&vals, &edges);
    hld.add_value(2, 10);
    vals[2] += 10;

    for u in 0..vals.len() {
        for v in 0..vals.len() {
            let mut parent = vec![usize::MAX; vals.len()];
            let mut q = VecDeque::new();
            q.push_back(u);
            parent[u] = u;
            while let Some(c) = q.pop_front() {
                if c == v {
                    break;
                }
                for &nxt in &adj[c] {
                    if parent[nxt] == usize::MAX {
                        parent[nxt] = c;
                        q.push_back(nxt);
                    }
                }
            }
            let mut expected = 0i64;
            let mut cur = v;
            loop {
                expected += vals[cur];
                if cur == u {
                    break;
                }
                cur = parent[cur];
            }
            assert_eq!(hld.path_sum(u, v), expected);
        }
    }
}
