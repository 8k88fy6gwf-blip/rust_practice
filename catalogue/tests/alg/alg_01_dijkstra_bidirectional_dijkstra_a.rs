#[test]
fn dijkstra_basic_and_unreachable() {
    let g = CsrGraph::from_edges(
        6,
        &[
            (0, 1, 7),
            (0, 2, 9),
            (0, 5, 14),
            (1, 2, 10),
            (1, 3, 15),
            (2, 3, 11),
            (2, 5, 2),
            (3, 4, 6),
            (5, 4, 9),
        ],
    );
    let (d, path) = dijkstra(&g, 0, 4).unwrap();
    assert_eq!(d, 20);
    assert_eq!(path, vec![0, 2, 5, 4]);
    assert_eq!(dijkstra(&g, 4, 0), None);
}

#[test]
fn single_node_source_equals_destination() {
    let g = CsrGraph::from_edges(3, &[(0, 1, 5)]);
    assert_eq!(dijkstra(&g, 2, 2), Some((0, vec![2])));
    assert_eq!(bidirectional_dijkstra(&g, 2, 2), Some(0));
    assert_eq!(astar(&g, 2, 2, |_| 0), Some((0, vec![2])));
}

#[test]
fn astar_and_bidirectional_match_dijkstra_on_grid() {
    let w = 8usize;
    let h = 8usize;
    let mut edges = Vec::new();
    for r in 0..h {
        for c in 0..w {
            let u = r * w + c;
            if r + 1 < h {
                let v = (r + 1) * w + c;
                let cost = ((r * 3 + c * 5) % 4 + 1) as u64;
                edges.push((u, v, cost));
                edges.push((v, u, cost));
            }
            if c + 1 < w {
                let v = r * w + (c + 1);
                let cost = ((r * 7 + c * 2) % 4 + 1) as u64;
                edges.push((u, v, cost));
                edges.push((v, u, cost));
            }
        }
    }
    let g = CsrGraph::from_edges(w * h, &edges);
    let src = 0;
    let dst = w * h - 1;
    let manhattan = |u: usize| {
        let (r, c) = (u / w, u % w);
        ((h - 1 - r) + (w - 1 - c)) as u64
    };

    let (d_dist, _) = dijkstra(&g, src, dst).unwrap();
    let (a_dist, a_path) = astar(&g, src, dst, manhattan).unwrap();
    let bi_dist = bidirectional_dijkstra(&g, src, dst).unwrap();

    assert_eq!(a_dist, d_dist);
    assert_eq!(bi_dist, d_dist);
    assert_eq!(a_path.first(), Some(&src));
    assert_eq!(a_path.last(), Some(&dst));
}

#[test]
fn parallel_edges_choose_cheapest() {
    let g = CsrGraph::from_edges(3, &[(0, 1, 100), (0, 1, 3), (1, 2, 4), (0, 2, 10)]);
    assert_eq!(dijkstra(&g, 0, 2), Some((7, vec![0, 1, 2])));
    assert_eq!(bidirectional_dijkstra(&g, 0, 2), Some(7));
    assert_eq!(astar(&g, 0, 2, |_| 0), Some((7, vec![0, 1, 2])));
}
