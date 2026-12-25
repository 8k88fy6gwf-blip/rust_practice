#[test]
fn path_nodes_match_binary_tree_indices() {
    assert_eq!(path_nodes(2, 0), vec![1, 2, 4]);
    assert_eq!(path_nodes(2, 3), vec![1, 3, 7]);
}

#[test]
fn oram_reads_writes_and_preserves_invariants() {
    let mut oram = PathOram::new(3, 2);
    oram.access(1, Some(b"alpha".to_vec()), 2);
    oram.access(2, Some(b"bravo".to_vec()), 5);
    oram.access(3, Some(b"charlie".to_vec()), 7);

    assert_eq!(oram.access(1, None, 6), b"alpha");
    assert_eq!(oram.access(2, Some(b"BRV".to_vec()), 0), b"BRV");
    assert_eq!(oram.access(3, None, 4), b"charlie");
    assert_eq!(oram.access(2, None, 3), b"BRV");
    assert_eq!(oram.access_count(), 7);
    assert!(oram.check_invariants());
}

#[test]
fn many_remaps_do_not_lose_blocks() {
    let mut oram = PathOram::new(3, 4);
    for id in 0..8 {
        oram.access(id, Some(vec![id as u8; 3]), (id * 3) % 8);
    }
    for id in 0..8 {
        let got = oram.access(id, None, (id * 5 + 1) % 8);
        assert_eq!(got, vec![id as u8; 3]);
    }
    assert!(oram.check_invariants());
}
