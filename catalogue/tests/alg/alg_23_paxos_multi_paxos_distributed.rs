#[test]
fn single_proposer_reaches_quorum_decision() {
    let mut acceptors: Vec<Acceptor<&str>> = (0..3).map(Acceptor::new).collect();
    let mut p = Proposer::new(1, 3);

    let prep = p.start_prepare(1, "alpha");
    let mut accept_msg = None;
    for a in &mut acceptors[..2] {
        if let Some(prom) = a.handle(prep.clone()) {
            if let Some(acc) = p.handle(prom) {
                accept_msg = Some(acc);
            }
        }
    }
    let accept_msg = accept_msg.expect("quorum promise yields Accept");
    for a in &mut acceptors[..2] {
        if let Some(ack) = a.handle(accept_msg.clone()) {
            p.handle(ack);
        }
    }
    assert_eq!(p.decided(), Some(&"alpha"));
}

#[test]
fn higher_ballot_adopts_previously_accepted_value() {
    let mut acceptors: Vec<Acceptor<&str>> = (0..3).map(Acceptor::new).collect();
    let mut p1 = Proposer::new(1, 3);
    let mut p2 = Proposer::new(2, 3);

    // P1 prepares & gets accepted on majority {0, 1}
    let prep1 = p1.start_prepare(1, "alpha");
    let mut acc1 = None;
    for a in &mut acceptors[..2] {
        let prom = a.handle(prep1.clone()).unwrap();
        if let Some(m) = p1.handle(prom) {
            acc1 = Some(m);
        }
    }
    let acc1 = acc1.unwrap();
    for a in &mut acceptors[..2] {
        let ack = a.handle(acc1.clone()).unwrap();
        p1.handle(ack);
    }
    assert_eq!(p1.decided(), Some(&"alpha"));

    // P2 tries to propose "beta" at round 2 on {1, 2}, must adopt "alpha"
    let prep2 = p2.start_prepare(2, "beta");
    let mut acc2 = None;
    for a in &mut acceptors[1..] {
        let prom = a.handle(prep2.clone()).unwrap();
        if let Some(m) = p2.handle(prom) {
            acc2 = Some(m);
        }
    }
    let acc2 = acc2.expect("p2 emits Accept");
    for a in &mut acceptors[1..] {
        let ack = a.handle(acc2.clone()).unwrap();
        p2.handle(ack);
    }
    assert_eq!(p2.decided(), Some(&"alpha"));
}

#[test]
fn acceptor_rejects_stale_ballots_and_duplicate_promises_do_not_count() {
    let mut a = Acceptor::new(0);
    assert!(a.handle(PaxosMsg::Prepare { from: 1, ballot: Ballot::new(5, 1) }).is_some());
    assert!(a.handle(PaxosMsg::Prepare { from: 2, ballot: Ballot::new(4, 2) }).is_none());
    assert!(a.handle(PaxosMsg::Accept { from: 2, ballot: Ballot::new(4, 2), value: "x" }).is_none());

    let mut p = Proposer::new(1, 3);
    p.start_prepare(5, "x");
    let dup = PaxosMsg::Promise { from: 0, ballot: Ballot::new(5, 1), accepted: None };
    assert!(p.handle(dup.clone()).is_none());
    assert!(p.handle(dup).is_none());
}
