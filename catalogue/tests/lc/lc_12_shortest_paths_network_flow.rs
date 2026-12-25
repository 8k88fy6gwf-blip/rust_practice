#[test]
fn dijkstra_shortest_paths() {
    let edges = [
        (0, 1, 4),
        (0, 2, 1),
        (2, 1, 2),
        (1, 3, 1),
        (2, 3, 5),
        (3, 4, 3),
    ];
    assert_eq!(
        dijkstra(6, &edges, 0),
        vec![Some(0), Some(3), Some(1), Some(4), Some(7), None]
    );
}

#[test]
fn dinic_classic_clrs_network() {
    let mut dinic = Dinic::new(6);
    dinic.add_edge(0, 1, 16);
    dinic.add_edge(0, 2, 13);
    dinic.add_edge(1, 2, 10);
    dinic.add_edge(2, 1, 4);
    dinic.add_edge(1, 3, 12);
    dinic.add_edge(3, 2, 9);
    dinic.add_edge(2, 4, 14);
    dinic.add_edge(4, 3, 7);
    dinic.add_edge(3, 5, 20);
    dinic.add_edge(4, 5, 4);
    assert_eq!(dinic.max_flow(0, 5), 23);
}

#[test]
fn dinic_bipartite_matching() {
    // Source 0, Left {1,2,3}, Right {4,5,6}, Sink 7
    let mut dinic = Dinic::new(8);
    for l in 1..=3 {
        dinic.add_edge(0, l, 1);
    }
    for r in 4..=6 {
        dinic.add_edge(r, 7, 1);
    }
    dinic.add_edge(1, 4, 1);
    dinic.add_edge(1, 5, 1);
    dinic.add_edge(2, 4, 1);
    dinic.add_edge(3, 5, 1);
    dinic.add_edge(3, 6, 1);
    assert_eq!(dinic.max_flow(0, 7), 3);
}

#[test]
fn dinic_disconnected() {
    let mut dinic = Dinic::new(4);
    dinic.add_edge(0, 1, 10);
    dinic.add_edge(2, 3, 10);
    assert_eq!(dinic.max_flow(0, 3), 0);
}
