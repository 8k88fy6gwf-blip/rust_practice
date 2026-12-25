use std::collections::{BTreeMap, VecDeque};

fn pump(nodes: &mut BTreeMap<u64, RaftNode>, queue: &mut VecDeque<(u64, Event)>) -> Vec<(u64, usize, String)> {
    let mut committed = Vec::new();
    while let Some((to, ev)) = queue.pop_front() {
        let actions = nodes.get_mut(&to).unwrap().step(ev);
        for act in actions {
            match act {
                Action::Send { to, event } => queue.push_back((to, event)),
                Action::Committed { index, command } => committed.push((to, index, command)),
            }
        }
    }
    committed
}

#[test]
fn three_node_election_and_replication() {
    let mut nodes = BTreeMap::new();
    nodes.insert(1, RaftNode::new(1, vec![2, 3]));
    nodes.insert(2, RaftNode::new(2, vec![1, 3]));
    nodes.insert(3, RaftNode::new(3, vec![1, 2]));

    let mut q = VecDeque::new();
    for act in nodes.get_mut(&1).unwrap().step(Event::ElectionTimeout) {
        if let Action::Send { to, event } = act {
            q.push_back((to, event));
        }
    }
    pump(&mut nodes, &mut q);
    assert_eq!(nodes[&1].role, Role::Leader);
    assert_eq!(nodes[&2].role, Role::Follower);
    assert_eq!(nodes[&3].role, Role::Follower);

    for act in nodes.get_mut(&1).unwrap().step(Event::ClientCommand("set x=1".into())) {
        if let Action::Send { to, event } = act {
            q.push_back((to, event));
        }
    }
    let committed = pump(&mut nodes, &mut q);
    assert!(committed.contains(&(1, 1, "set x=1".into())));

    // Heartbeat propagates commit_index to followers.
    for act in nodes.get_mut(&1).unwrap().step(Event::HeartbeatTick) {
        if let Action::Send { to, event } = act {
            q.push_back((to, event));
        }
    }
    let committed2 = pump(&mut nodes, &mut q);
    assert!(committed2.contains(&(2, 1, "set x=1".into())));
    assert!(committed2.contains(&(3, 1, "set x=1".into())));
}

#[test]
fn rejects_stale_log_candidate() {
    let mut node = RaftNode::new(2, vec![1, 3]);
    node.current_term = 2;
    node.log.push(LogEntry { term: 2, command: "a".into() });

    let actions = node.step(Event::RequestVote {
        term: 2,
        candidate_id: 1,
        last_log_index: 1,
        last_log_term: 1,
    });
    assert_eq!(
        actions,
        vec![Action::Send {
            to: 1,
            event: Event::RequestVoteResp {
                term: 2,
                from: 2,
                vote_granted: false,
            }
        }]
    );
}

#[test]
fn leader_steps_down_on_higher_term() {
    let mut leader = RaftNode::new(1, vec![2, 3]);
    leader.current_term = 1;
    leader.role = Role::Leader;

    leader.step(Event::AppendEntriesResp {
        term: 5,
        from: 2,
        success: false,
        match_index: 0,
    });
    assert_eq!(leader.role, Role::Follower);
    assert_eq!(leader.current_term, 5);
}

#[test]
fn single_node_commits_immediately() {
    let mut node = RaftNode::new(1, vec![]);
    assert_eq!(node.step(Event::ElectionTimeout), vec![]);
    assert_eq!(node.role, Role::Leader);
    let actions = node.step(Event::ClientCommand("ping".into()));
    assert_eq!(
        actions,
        vec![Action::Committed {
            index: 1,
            command: "ping".into(),
        }]
    );
}
