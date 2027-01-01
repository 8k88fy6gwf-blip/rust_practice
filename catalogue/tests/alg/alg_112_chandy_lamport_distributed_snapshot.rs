#[test]
fn snapshot_after_message_delivery_is_consistent() {
    let mut sim = SnapshotSim::new(2);
    sim.send(0, 1, 5);
    sim.deliver(0, 1);
    sim.initiate_snapshot(0);
    sim.drain();
    let snap = sim.snapshot();
    assert_eq!(snap.states, vec![Some(0), Some(5)]);
    assert_eq!(sim.total_snapshot_value(), Some(5));
    assert!(sim.is_complete());
    assert!(snap.channels.values().all(|v| v.is_empty()));
}

#[test]
fn in_flight_messages_are_recorded_in_channel_state() {
    let mut sim = SnapshotSim::new(2);
    sim.initiate_snapshot(1); // marker 1->0
    sim.send(0, 1, 7);        // sent before 0 snapshots
    sim.deliver(1, 0);        // marker arrives at 0 -> 0 snapshots, queues marker 0->1 after msg
    assert!(sim.deliver(0, 1).is_some()); // delivers Message(7) across cut
    sim.deliver(0, 1);        // delivers marker 0->1
    sim.deliver(1, 0);        // deliver remaining marker if any
    sim.drain();
    let snap = sim.snapshot();
    assert_eq!(snap.states, vec![Some(0), Some(0)]);
    assert_eq!(snap.channels.get(&(0, 1)).cloned().unwrap_or_default(), vec![7]);
    assert_eq!(sim.total_snapshot_value(), Some(7));
}

#[test]
fn completes_with_markers_and_multiple_processes() {
    let mut sim = SnapshotSim::new(3);
    sim.send(0, 2, 3);
    sim.send(2, 1, 4);
    sim.initiate_snapshot(0);
    assert!(!sim.is_complete());
    sim.drain();
    assert!(sim.is_complete());
    assert!(sim.total_snapshot_value().is_some());
    assert!(sim.can_deliver_marker(0, 1) == false);
    let snap = sim.snapshot();
    assert_eq!(snap.states.len(), 3);
    assert!(snap.channels.len() <= 6);
}
