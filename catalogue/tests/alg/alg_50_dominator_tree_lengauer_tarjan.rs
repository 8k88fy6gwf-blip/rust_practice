fn naive_dominates(n: usize, edges: &[(usize, usize)], root: usize, a: usize, b: usize) -> bool {
    if a == b { return true; }
    let mut seen = vec![false; n];
    let mut stack = vec![root];
    seen[root] = true;
    while let Some(u) = stack.pop() {
        if u == a { continue; }
        for &(x, y) in edges {
            if x == u && !seen[y] && y != a {
                if y == b { return false; }
                seen[y] = true;
                stack.push(y);
            }
        }
    }
    !seen[b]
}

#[test]
fn diamond_and_loop_dominators_match_oracle() {
    let edges = vec![(0,1),(0,2),(1,3),(2,3),(3,4),(4,3)];
    let dt = DominatorTree::new(5, &edges, 0);
    assert_eq!(dt.immediate_dominator(0), Some(0));
    assert_eq!(dt.immediate_dominator(1), Some(0));
    assert_eq!(dt.immediate_dominator(3), Some(0));
    assert_eq!(dt.immediate_dominator(4), Some(3));
    for a in 0..5 { for b in 0..5 {
        assert_eq!(dt.dominates(a, b), naive_dominates(5, &edges, 0, a, b), "a={a} b={b}");
    }}
    assert_eq!(dt.dominators(4), vec![0, 3, 4]);
}

#[test]
fn irreducible_cfg_dominance_frontiers() {
    // Entry 0 -> 1 -> 2; 1 -> 3; 2 -> 3; 3 -> 2 (irreducible loop entry 2)
    let edges = vec![(0,1),(1,2),(2,3),(1,3),(3,2)];
    let dt = DominatorTree::new(4, &edges, 0);
    assert_eq!(dt.immediate_dominator(2), Some(1));
    assert_eq!(dt.immediate_dominator(3), Some(1));
    let df = dt.dominance_frontier(&edges);
    assert!(df[1].is_empty());
    assert!(df[2].contains(&3));
    assert!(df[3].contains(&2));
}

#[test]
fn unreachable_nodes_have_no_dominators() {
    let edges = vec![(0,1),(2,3)];
    let dt = DominatorTree::new(4, &edges, 0);
    assert!(dt.is_reachable(1));
    assert!(!dt.is_reachable(2));
    assert_eq!(dt.immediate_dominator(2), None);
    assert!(dt.dominators(2).is_empty());
    assert!(!dt.dominates(0, 2));
}
