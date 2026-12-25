#[test]
fn asap_schedules_chain_and_parallel_branches() {
    let nodes = [
        IrNode { id: 0, kind: OpKind::Mul, latency: 2, deps: vec![] },
        IrNode { id: 1, kind: OpKind::Mul, latency: 2, deps: vec![] },
        IrNode { id: 2, kind: OpKind::Add, latency: 1, deps: vec![0, 1] },
    ];
    let sched = schedule_asap(&nodes).unwrap();
    assert_eq!(sched.start_cycles, vec![0, 0, 2]);
    assert_eq!(sched.total_latency, 3);
}

#[test]
fn resource_constraint_serializes_multipliers() {
    let nodes = [
        IrNode { id: 0, kind: OpKind::Mul, latency: 2, deps: vec![] },
        IrNode { id: 1, kind: OpKind::Mul, latency: 2, deps: vec![] },
        IrNode { id: 2, kind: OpKind::Add, latency: 1, deps: vec![0, 1] },
    ];
    let sched = schedule_resource_constrained(&nodes, 1).unwrap();
    assert_ne!(sched.start_cycles[0], sched.start_cycles[1]);
    assert!(sched.start_cycles[2] >= sched.start_cycles[0] + 2);
    assert!(sched.start_cycles[2] >= sched.start_cycles[1] + 2);
    assert_eq!(sched.total_latency, 4);
}

#[test]
fn detects_cycles_and_missing_dependencies() {
    let cycle = [
        IrNode { id: 0, kind: OpKind::Add, latency: 1, deps: vec![1] },
        IrNode { id: 1, kind: OpKind::Sub, latency: 1, deps: vec![0] },
    ];
    assert!(schedule_asap(&cycle).is_err());

    let missing = [IrNode { id: 0, kind: OpKind::Shift, latency: 1, deps: vec![99] }];
    assert!(schedule_asap(&missing).is_err());
}
