#[test]
fn bellman_ford_shortest_paths_and_negative_edges() {
    let edges = [(0,1,4),(0,2,5),(1,2,-3),(2,3,2),(1,3,10)];
    let d = bellman_ford(4, &edges, 0).unwrap();
    assert_eq!(d, vec![0, 4, 1, 3]);
    let unreachable = bellman_ford(3, &[(0,1,1)], 0).unwrap();
    assert_eq!(unreachable[2], INF);
}

#[test]
fn detects_negative_cycles() {
    let edges = [(0,1,1),(1,2,-3),(2,0,1)];
    assert!(bellman_ford(3, &edges, 0).is_none());
    let (d, neg) = floyd_warshall(3, &edges);
    assert!(neg);
    assert!(d[0][0] < 0);
    let unreachable_neg = [(0,1,1),(2,3,-2),(3,2,-2)];
    assert!(bellman_ford(4, &unreachable_neg, 0).is_some());
    let (_, neg2) = floyd_warshall(4, &unreachable_neg);
    assert!(neg2);
}

#[test]
fn floyd_warshall_matches_expected_matrix() {
    let edges = [(0,1,3),(0,2,8),(1,3,1),(2,3,2),(3,0,5)];
    let (d, neg) = floyd_warshall(4, &edges);
    assert!(!neg);
    assert_eq!(d[0][3], 4);
    assert_eq!(d[1][0], 6);
    assert_eq!(d[2][1], 10);
    assert_eq!(d[3][2], 13);
}
