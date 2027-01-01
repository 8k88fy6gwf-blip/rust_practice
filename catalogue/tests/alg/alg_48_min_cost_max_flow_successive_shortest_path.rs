#[test]
fn assignment_style_transport_costs() {
    // 2 sources (supply 10, 10) -> 2 sinks (demand 8, 12) via complete costs.
    let mut m = MinCostFlow::new(6);
    let s = 4; let t = 5;
    m.add_edge(s, 0, 10, 0); m.add_edge(s, 1, 10, 0);
    m.add_edge(0, 2, 10, 4); m.add_edge(0, 3, 10, 6);
    m.add_edge(1, 2, 10, 2); m.add_edge(1, 3, 10, 5);
    m.add_edge(2, t, 8, 0); m.add_edge(3, t, 12, 0);
    let (flow, cost) = m.min_cost_max_flow(s, t);
    assert_eq!(flow, 20);
    // source 1 -> sink 2 (8 units * 2) + sink 3 (2*5), source 0 -> sink 3 (10*6)
    assert_eq!(cost, 8 * 2 + 2 * 5 + 10 * 6);
    assert_eq!(m.edge_flow(1, 2), 8);
    assert_eq!(m.edge_flow(0, 3), 10);
}

#[test]
fn negative_costs_are_handled() {
    let mut m = MinCostFlow::new(4);
    m.add_edge(0, 1, 2, 1);
    m.add_edge(1, 3, 2, 1);
    m.add_edge(0, 2, 2, 5);
    m.add_edge(2, 1, 2, -4);
    m.add_edge(2, 3, 2, 1);
    let (flow, cost) = m.min_cost_max_flow(0, 3);
    assert_eq!(flow, 4);
    // 0->1->3 cost 2 per unit for 2; 0->2->3 cost 6 per unit for 2 => 16
    assert_eq!(cost, 2 * 2 + 2 * 6);
}

#[test]
fn unreachable_sink_and_zero_demand() {
    let mut m = MinCostFlow::new(3);
    m.add_edge(0, 1, 5, 1);
    assert_eq!(m.min_cost_max_flow(0, 2), (0, 0));
    assert_eq!(m.min_cost_flow_of_value(0, 2, 1), None);
}
