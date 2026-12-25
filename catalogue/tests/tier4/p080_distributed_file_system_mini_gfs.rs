fn srv(id: &str, rack: &str, used: u64, cap: u64, healthy: bool) -> ChunkServer {
    ChunkServer {
        id: id.into(),
        rack: rack.into(),
        used_bytes: used,
        capacity_bytes: cap,
        healthy,
    }
}

#[test]
fn prefers_distinct_racks_and_lowest_utilization() {
    let servers = vec![
        srv("s1", "r1", 10, 100, true),
        srv("s2", "r1", 15, 100, true),
        srv("s3", "r2", 40, 100, true),
        srv("s4", "r3", 25, 100, true),
    ];
    let plan = select_replicas(42, 10, &servers, 3).unwrap();
    assert_eq!(plan.chunk_id, 42);
    assert_eq!(plan.primary, "s1");
    assert_eq!(plan.replicas, vec!["s1", "s4", "s3"]);
}

#[test]
fn skips_unhealthy_and_full_servers_and_falls_back_same_rack() {
    let servers = vec![
        srv("down", "r1", 0, 100, false),
        srv("full", "r2", 95, 100, true),
        srv("a", "r3", 20, 100, true),
        srv("b", "r3", 30, 100, true),
    ];
    let plan = select_replicas(7, 10, &servers, 2).unwrap();
    assert_eq!(plan.replicas, vec!["a", "b"]);
}

#[test]
fn placement_errors() {
    let servers = vec![srv("only", "r1", 0, 100, true)];
    assert_eq!(select_replicas(1, 10, &servers, 0), Err(PlacementError::ZeroReplicas));
    assert_eq!(
        select_replicas(1, 10, &servers, 2),
        Err(PlacementError::InsufficientServers {
            requested: 2,
            available: 1,
        })
    );
}

#[test]
fn checksum_detects_corruption() {
    let data = b"chunk-payload-block-001";
    let sum = fnv1a_32(data);
    assert!(verify_chunk_checksum(data, sum));
    let mut bad = data.to_vec();
    bad[5] ^= 0x01;
    assert!(!verify_chunk_checksum(&bad, sum));
}
