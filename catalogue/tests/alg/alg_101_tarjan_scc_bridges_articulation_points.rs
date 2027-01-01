#[test]
fn scc_handles_cycles_and_disconnected_nodes() {
    let edges = [(0,1),(1,2),(2,0),(2,3),(3,4),(4,5),(5,3),(6,6)];
    let comps = tarjan_scc(7, &edges);
    assert!(comps.contains(&vec![0,1,2]));
    assert!(comps.contains(&vec![3,4,5]));
    assert!(comps.contains(&vec![6]));
    assert_eq!(comps.len(), 3);
}

#[test]
fn bridges_and_articulation_points_basic() {
    let edges = [(0,1),(1,2),(2,0),(1,3),(3,4)];
    let (mut b, a) = bridges_and_articulation_points(5, &edges);
    b.sort_unstable();
    assert_eq!(b, vec![(1,3),(3,4)]);
    assert_eq!(a, vec![1,3]);
    let (empty_b, empty_a) = bridges_and_articulation_points(2, &[]);
    assert!(empty_b.is_empty() && empty_a.is_empty());
}

#[test]
fn parallel_edges_are_not_bridges() {
    let edges = [(0,1),(0,1),(1,2)];
    let (b, a) = bridges_and_articulation_points(3, &edges);
    assert_eq!(b, vec![(1,2)]);
    assert_eq!(a, vec![1]);
    assert_eq!(tarjan_scc(3, &[]).len(), 3);
}
