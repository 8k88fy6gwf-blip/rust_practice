#[test]
fn csr_graph_stores_sorted_unique_neighbors() {
    let g = CsrGraph::from_edges(4, &[(0, 2), (0, 1), (0, 2), (1, 3)]);
    assert_eq!(g.row_ptr, vec![0, 2, 3, 3, 3]);
    assert_eq!(g.neighbors(0), &[1, 2]);
    assert_eq!(g.neighbors(1), &[3]);
    assert_eq!(g.neighbors(2), &[]);
}

#[test]
fn reachable_from_handles_cycles() {
    let g = CsrGraph::from_edges(4, &[(0, 1), (1, 2), (2, 0), (2, 3)]);
    assert_eq!(reachable_from(&g, 0), vec![0, 1, 2, 3]);
    assert_eq!(reachable_from(&g, 3), Vec::<usize>::new());
}

#[test]
fn transitive_closure_computes_all_pairs() {
    let g = CsrGraph::from_edges(3, &[(0, 1), (1, 2)]);
    assert_eq!(transitive_closure(&g), vec![(0, 1), (0, 2), (1, 2)]);
}
