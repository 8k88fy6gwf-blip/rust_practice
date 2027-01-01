fn sample() -> FlowNetwork {
    let mut g = FlowNetwork::new(6);
    for (u, v, c) in [(0,1,16),(0,2,13),(1,2,10),(1,3,12),(2,3,9),(2,4,14),(3,4,7),(3,5,20),(4,5,4)] {
        g.add_edge(u, v, c);
    }
    g
}

#[test]
fn clrs_network_both_solvers() {
    let mut a = sample();
    let mut b = sample();
    let fa = a.max_flow_dinic(0, 5);
    let fb = b.max_flow_push_relabel(0, 5);
    assert_eq!(fa, 24);
    assert_eq!(fb, 24);
    assert_eq!(a.flow_value(0), fa);
    assert_eq!(b.flow_value(0), fb);
}

#[test]
fn flow_conservation_and_edge_flow_tracking() {
    let mut g = sample();
    let f = g.max_flow_dinic(0, 5);
    for v in 1..5 {
        let inflow: i64 = (0..6).map(|u| g.edge_flow(u, v)).sum();
        let outflow: i64 = (0..6).map(|w| g.edge_flow(v, w)).sum();
        assert_eq!(inflow, outflow, "conservation at {v}");
    }
    assert_eq!(g.edge_flow(0, 1) + g.edge_flow(0, 2), f);
    let reach = g.min_cut_reachable(0);
    let cut_cap: i64 = g.edges.iter().filter(|e| e.cap > 0 && reach[e.from] && !reach[e.to]).map(|e| e.cap).sum();
    assert_eq!(cut_cap, f);
}

#[test]
fn parallel_edges_and_zero_capacity() {
    let mut g = FlowNetwork::new(4);
    g.add_edge(0, 1, 5);
    g.add_edge(0, 1, 7);
    g.add_edge(1, 2, 6);
    g.add_edge(2, 3, 0);
    g.add_edge(1, 3, 5);
    assert_eq!(g.max_flow_dinic(0, 3), 5);
    let mut h = FlowNetwork::new(3);
    h.add_edge(0, 1, 0);
    h.add_edge(1, 2, 5);
    assert_eq!(h.max_flow_push_relabel(0, 2), 0);
}
