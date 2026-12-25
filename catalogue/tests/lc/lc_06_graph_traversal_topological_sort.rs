#[test]
fn kahn_toposort_dag_and_cycle() {
    let edges = [(5, 2), (5, 0), (4, 0), (4, 1), (2, 3), (3, 1)];
    let order = kahn_toposort(6, &edges).expect("DAG must have topo order");
    assert_eq!(order.len(), 6);
    let mut pos = [0usize; 6];
    for (i, &u) in order.iter().enumerate() {
        pos[u] = i;
    }
    for &(u, v) in &edges {
        assert!(pos[u] < pos[v]);
    }
    assert_eq!(kahn_toposort(3, &[(0, 1), (1, 2), (2, 0)]), None);
}

#[test]
fn cycle_detection_cases() {
    assert!(!has_directed_cycle(4, &[(0, 1), (1, 2), (0, 2), (2, 3)]));
    assert!(has_directed_cycle(4, &[(0, 1), (1, 2), (2, 0), (2, 3)]));
    assert!(has_directed_cycle(2, &[(1, 1)]));
}

#[test]
fn bipartite_coloring_cases() {
    let edges = [(0, 1), (1, 2), (2, 3), (3, 0), (4, 5)];
    let c = bipartite_coloring(6, &edges).expect("even cycle + edge is bipartite");
    for &(u, v) in &edges {
        assert_ne!(c[u], c[v]);
    }
    assert_eq!(bipartite_coloring(3, &[(0, 1), (1, 2), (2, 0)]), None);
}

#[test]
fn bfs_shortest_distances_cases() {
    let edges = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4)];
    assert_eq!(
        bfs_shortest_distances(6, &edges, 0),
        vec![Some(0), Some(1), Some(1), Some(2), Some(3), None]
    );
}
