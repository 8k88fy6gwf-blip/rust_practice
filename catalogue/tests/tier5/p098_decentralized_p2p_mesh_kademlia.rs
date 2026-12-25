fn id_with_last(byte: u8) -> NodeId {
    let mut arr = [0u8; 32];
    arr[31] = byte;
    NodeId(arr)
}

#[test]
fn xor_distance_and_bucket_index() {
    let local = NodeId([0u8; 32]);
    assert_eq!(bucket_index(local, local), None);
    assert_eq!(bucket_index(local, id_with_last(1)), Some(0));
    assert_eq!(bucket_index(local, id_with_last(0x80)), Some(7));

    let mut far = [0u8; 32];
    far[0] = 0x80;
    assert_eq!(bucket_index(local, NodeId(far)), Some(255));
}

#[test]
fn routing_table_enforces_k_and_ignores_self() {
    let local = id_with_last(0);
    let mut rt = RoutingTable::new(local, 2);
    assert!(!rt.insert(local));
    assert!(rt.insert(id_with_last(0b1000))); // bucket 3
    assert!(rt.insert(id_with_last(0b1001))); // bucket 3
    assert!(!rt.insert(id_with_last(0b1010))); // bucket 3 full
    assert!(rt.insert(id_with_last(0b1000))); // promote existing succeeds
}

#[test]
fn closest_sorts_by_xor_distance() {
    let local = id_with_last(0);
    let mut rt = RoutingTable::new(local, 4);
    for b in [0b0100, 0b0010, 0b0111, 0b1000] {
        rt.insert(id_with_last(b));
    }
    let res = rt.closest(id_with_last(0b0110), 2);
    // XOR distances to 0b0110: 0b0111 -> 1, 0b0100 -> 2, 0b0010 -> 4, 0b1000 -> 14
    assert_eq!(res, vec![id_with_last(0b0111), id_with_last(0b0100)]);
}
