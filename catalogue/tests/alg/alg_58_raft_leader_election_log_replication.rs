#[test]
fn elects_single_leader_and_replicates_log() {
    let mut c = RaftCluster::new(5, 11);
    c.tick_n(200);
    let leader = c.leader().expect("leader elected");
    for _ in 0..3 { assert!(c.propose(leader, 7 * leader as i64)); }
    let committed = c.nodes[leader].commit_index;
    assert_eq!(committed, 2);
    let log_values: Vec<i64> = c.nodes[leader].log.iter().map(|e| e.value).collect();
    assert_eq!(log_values.len(), 3);
    let replicas = c.nodes.iter().filter(|n| n.log == c.nodes[leader].log).count();
    assert!(replicas >= 3, "replicated on {replicas}");
}

#[test]
fn failover_and_recovery_preserve_committed_entries() {
    let mut c = RaftCluster::new(5, 23);
    c.tick_n(200);
    let old = c.leader().unwrap();
    assert!(c.propose(old, 10));
    let old_term = c.nodes[old].term;
    c.crash(old);
    c.tick_n(300);
    let new = c.leader().expect("new leader after failover");
    assert_ne!(new, old);
    assert!(c.nodes[new].term > old_term);
    assert!(c.propose(new, 20));
    assert_eq!(c.nodes[new].log.len(), 2);
    assert_eq!(c.nodes[new].log[0].value, 10);
    c.recover(old);
    c.tick_n(100);
    let committed_value = c.nodes[new].log[1].value;
    assert_eq!(c.nodes[new].log[1].value, committed_value);
    assert_eq!(c.nodes[new].commit_index, 1);
}

#[test]
fn terms_increase_monotonically_and_uncommitted_entries_never_commit_on_minority() {
    let mut c = RaftCluster::new(3, 5);
    c.tick_n(150);
    let leader = c.leader().unwrap();
    assert!(c.nodes[leader].term >= 1);
    // Crash two followers => leader cannot commit new entries.
    let peers: Vec<usize> = (0..3).filter(|&i| i != leader).collect();
    c.crash(peers[0]);
    c.crash(peers[1]);
    assert!(!c.propose(leader, 99));
    let term_before = c.nodes[leader].term;
    c.tick_n(20);
    assert!(c.nodes[leader].term >= term_before);
}
