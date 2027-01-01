fn tree() -> Hld {
    // 0-1,0-2,1-3,1-4,2-5
    Hld::new(6, 0, &[(0,1),(0,2),(1,3),(1,4),(2,5)], &[10,20,30,40,50,60])
}

#[test]
fn hld_lca_depth_subtree_and_path_queries() {
    let h = tree();
    assert_eq!(h.lca(3, 5), 0);
    assert_eq!(h.lca(3, 4), 1);
    assert_eq!(h.subtree_size(1), 3);
    assert_eq!(h.subtree_size(0), 6);
    assert_eq!(h.path_sum(3, 5), 40 + 20 + 10 + 30 + 60);
    assert_eq!(h.path_sum(4, 4), 50);
    assert_eq!(h.path_max(3, 5), 60);
    assert_eq!(h.path_max(3, 4), 50);
}

#[test]
fn link_cut_tree_dynamic_connectivity_and_paths() {
    let mut lct = LinkCutTree::new(&[1, 2, 4, 8, 16, 32]);
    assert!(!lct.connected(0, 5));
    lct.link(0, 1);
    lct.link(1, 2);
    lct.link(2, 3);
    assert!(lct.connected(0, 3));
    assert_eq!(lct.path_sum(0, 3), Some(1 + 2 + 4 + 8));
    lct.set_value(2, 10);
    assert_eq!(lct.path_sum(0, 3), Some(1 + 2 + 10 + 8));
    lct.cut(1, 2);
    assert!(!lct.connected(0, 3));
    assert_eq!(lct.path_sum(0, 3), None);
    lct.link(1, 4);
    assert_eq!(lct.path_sum(3, 0), None);
    assert_eq!(lct.path_sum(0, 4), Some(1 + 2 + 16));
}

#[test]
fn re_rooted_links_keep_connectivity_consistent() {
    let mut lct = LinkCutTree::new(&[5, 6, 7, 8]);
    lct.link(0, 1);
    lct.link(2, 3);
    lct.link(1, 2);
    assert_eq!(lct.path_sum(0, 3), Some(26));
    lct.make_root(0);
    assert_eq!(lct.find_root(3), 0);
    lct.cut(0, 1);
    assert!(!lct.connected(0, 3));
}
