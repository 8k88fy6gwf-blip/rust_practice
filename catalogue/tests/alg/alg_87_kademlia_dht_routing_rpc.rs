fn ids() -> Vec<u64> {
    vec![
        0x1000000000000000, 0x2000000000000000, 0x3000000000000000,
        0x4000000000000000, 0x5000000000000000, 0x6000000000000000,
        0x7000000000000000, 0x8000000000000000, 0x9000000000000000,
        0xA000000000000000,
    ]
}

#[test]
fn buckets_respect_k_and_xor_ordering() {
    let net = KadNetwork::new(&ids(), 3);
    for node in &net.nodes {
        for bucket in &node.buckets { assert!(bucket.len() <= 3); }
        assert_eq!(node.peers().len(), node.peers().iter().collect::<std::collections::HashSet<_>>().len());
        let closest = node.closest(node.id ^ 1, 3);
        assert!(closest.len() <= 3);
        let mut expect = node.peers();
        expect.sort_by_key(|&p| p ^ (node.id ^ 1));
        expect.truncate(3);
        assert_eq!(closest, expect);
    }
    let mut n = KadNode::new(0, 2);
    for p in 1..=10u64 { n.insert_peer(p); }
    assert!(n.peers().len() <= 2 * 64);
    let sizes = n.bucket_sizes();
    assert_eq!(sizes.len(), 64);
    assert!(n.insert_peer(0) == false);
}

#[test]
fn iterative_lookup_stores_and_retrieves_values() {
    let all = ids();
    let mut net = KadNetwork::new(&all, 3);
    let key = 0xDEADBEEFCAFEBABEu64;
    let stored = net.store(all[0], key, "hello kademlia".to_string());
    assert!(stored >= 1 && stored <= 3, "stored {stored}");
    let replicas = net.replicas_of(key);
    assert_eq!(replicas.len(), stored);
    // Retrieval from a distant node succeeds through the distributed lookup.
    let value = net.get(all[7], key).expect("value found via FIND_VALUE");
    assert_eq!(value, "hello kademlia");
    let rpc = net.find_value_rpc(all[9], key);
    assert!(rpc.response && rpc.queried >= 1 && rpc.value == Some("hello kademlia".to_string()));
    assert_eq!(net.get(all[3], 42), None);
    let closest = net.lookup_nodes(all[4], key);
    assert_eq!(closest.len(), 3);
    let mut sorted = all.clone();
    sorted.sort_by_key(|&id| id ^ key);
    sorted.truncate(3);
    // Network tables may drop some far peers, but lookup must return the k closest IDs.
    assert_eq!(closest, sorted);
}

#[test]
fn refresh_populates_buckets_and_unknown_ids_are_handled() {
    let mut node = KadNode::new(0xFFFF, 4);
    assert_eq!(node.refresh(&[1, 2, 3, 4]), 4);
    assert!(node.peers().contains(&1));
    assert!(node.closest(0xFFFF, 10).len() <= 10);
    let net = KadNetwork::new(&[1, 2, 3], 2);
    assert!(net.node(99).is_none());
    assert_eq!(net.lookup_nodes(1, 5).len(), 2);
}
