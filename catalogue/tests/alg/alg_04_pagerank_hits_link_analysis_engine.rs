#[test]
fn cycle_graph_has_uniform_pagerank() {
    let g = LinkGraph::from_edges(4, &[(0, 1), (1, 2), (2, 3), (3, 0)]);
    let pr = pagerank(&g, 0.85, 200, 1e-12);
    for r in pr {
        assert!((r - 0.25).abs() < 1e-8);
    }
}

#[test]
fn dangling_nodes_preserve_total_probability_mass() {
    // Nodes 2 and 3 are dangling sinks.
    let g = LinkGraph::from_edges(4, &[(0, 1), (0, 2), (1, 3)]);
    let pr = pagerank(&g, 0.85, 500, 1e-12);
    let sum: f64 = pr.iter().sum();
    assert!((sum - 1.0).abs() < 1e-9, "mass leaked: sum = {sum}");
    assert!(pr[2] > 0.0 && pr[3] > 0.0);
}

#[test]
fn star_center_gets_highest_rank() {
    // 1, 2, 3, 4 all point to 0; 0 points only to 1.
    let g = LinkGraph::from_edges(5, &[(1, 0), (2, 0), (3, 0), (4, 0), (0, 1)]);
    let pr = pagerank(&g, 0.85, 500, 1e-12);
    let sum: f64 = pr.iter().sum();
    assert!((sum - 1.0).abs() < 1e-9);
    for i in 1..5 {
        assert!(pr[0] > pr[i], "expected pr[0] ({}) > pr[{i}] ({})", pr[0], pr[i]);
    }
    // Nodes 2, 3, 4 are symmetric.
    assert!((pr[2] - pr[3]).abs() < 1e-10);
    assert!((pr[3] - pr[4]).abs() < 1e-10);
}

#[test]
fn hits_distinguishes_hubs_and_authorities() {
    // 0 and 1 are hubs pointing to authorities 2 and 3.
    let g = LinkGraph::from_edges(4, &[(0, 2), (0, 3), (1, 2), (1, 3)]);
    let (hubs, auth) = hits(&g, 100, 1e-12);
    assert!(hubs[0] > 0.6 && hubs[1] > 0.6);
    assert!(hubs[2].abs() < 1e-9 && hubs[3].abs() < 1e-9);
    assert!(auth[2] > 0.6 && auth[3] > 0.6);
    assert!(auth[0].abs() < 1e-9 && auth[1].abs() < 1e-9);
}
