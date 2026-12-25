#[test]
fn reachability_detects_dead_basic_block() {
    let mut cfg = Cfg::new(4);
    cfg.add_edge(0, 1);
    cfg.add_edge(1, 2);
    let r = cfg.reachable(0);
    assert!(r.contains(&0) && r.contains(&1) && r.contains(&2));
    assert!(!r.contains(&3));
    assert_eq!(cfg.num_blocks(), 4);
}

#[test]
fn diamond_cfg_dominators() {
    // 0 -> {1, 2} -> 3
    let mut cfg = Cfg::new(4);
    cfg.add_edge(0, 1);
    cfg.add_edge(0, 2);
    cfg.add_edge(1, 3);
    cfg.add_edge(2, 3);

    let dom = cfg.dominators(0);
    assert_eq!(dom[0].iter().copied().collect::<Vec<_>>(), vec![0]);
    assert_eq!(dom[1].iter().copied().collect::<Vec<_>>(), vec![0, 1]);
    assert_eq!(dom[2].iter().copied().collect::<Vec<_>>(), vec![0, 2]);
    assert_eq!(dom[3].iter().copied().collect::<Vec<_>>(), vec![0, 3]);
    assert!(cfg.dominates(0, 0, 3));
    assert!(!cfg.dominates(0, 1, 3));
}

#[test]
fn loop_back_edge_preserves_dominators() {
    // 0 -> 1 -> 2 -> 1, 2 -> 3
    let mut cfg = Cfg::new(4);
    cfg.add_edge(0, 1);
    cfg.add_edge(1, 2);
    cfg.add_edge(2, 1);
    cfg.add_edge(2, 3);
    assert!(cfg.dominates(0, 1, 2));
    assert!(cfg.dominates(0, 1, 3));
    assert!(!cfg.dominates(0, 2, 1));
}
