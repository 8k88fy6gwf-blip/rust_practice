#[test]
fn colors_cycles_complete_graphs_and_cliques() {
    let k4 = InterferenceGraph { n: 4, adj: vec![BTreeSet::new(); 0] };
    let _ = k4;
    let mut g = InterferenceGraph::new(4);
    for i in 0..4 { for j in i + 1..4 { g.add_edge(i, j); } }
    assert!(chaitin_briggs(&g, 3).is_none());
    let c4 = chaitin_briggs(&g, 4).unwrap();
    assert!(verify_coloring(&g, &c4, 4));
    assert_eq!(g.edge_count(), 6);

    let mut cyc = InterferenceGraph::new(6);
    for i in 0..6 { cyc.add_edge(i, (i + 1) % 6); }
    let c2 = chaitin_briggs(&cyc, 2).unwrap();
    assert!(verify_coloring(&cyc, &c2, 2));
}

#[test]
fn live_interval_overlap_builds_interference() {
    let ranges = [(0, 5), (4, 8), (6, 10), (20, 30)];
    let g = build_interference_graph(&ranges);
    assert_eq!(g.edge_count(), 2);
    assert_eq!(g.neighbors(0), vec![1]);
    assert_eq!(g.degree(3), 0);
    let colors = allocate_registers(&ranges, 2).unwrap();
    assert!(verify_coloring(&g, &colors, 2));
    assert_eq!(colors[3] <= 1, true);
}

#[test]
fn invalid_coloring_and_degenerate_graphs() {
    let mut g = InterferenceGraph::new(3);
    g.add_edge(0, 1);
    assert!(!verify_coloring(&g, &[0, 0, 0], 2));
    assert!(verify_coloring(&g, &[0, 1, 1], 2));
    assert!(chaitin_briggs(&g, 0).is_none());
    let empty = InterferenceGraph::new(0);
    assert_eq!(chaitin_briggs(&empty, 0), Some(vec![]));
}
