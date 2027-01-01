//! Conflict-serializability graph and topological order for a schedule.

use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op { Read(u32), Write(u32) }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduledOp { pub txn: u32, pub op: Op }

pub fn conflict_graph(schedule: &[ScheduledOp]) -> BTreeMap<u32, BTreeSet<u32>> {
    let mut nodes = BTreeSet::new();
    for step in schedule { nodes.insert(step.txn); }
    let mut graph: BTreeMap<u32, BTreeSet<u32>> = nodes.into_iter().map(|t| (t, BTreeSet::new())).collect();
    for i in 0..schedule.len() {
        for j in i + 1..schedule.len() {
            let (a, b) = (schedule[i], schedule[j]);
            if a.txn == b.txn { continue; }
            let (item_a, write_a) = match a.op { Op::Read(x) => (x, false), Op::Write(x) => (x, true) };
            let (item_b, write_b) = match b.op { Op::Read(x) => (x, false), Op::Write(x) => (x, true) };
            if item_a == item_b && (write_a || write_b) {
                graph.get_mut(&a.txn).unwrap().insert(b.txn);
            }
        }
    }
    graph
}

pub fn serial_order(schedule: &[ScheduledOp]) -> Option<Vec<u32>> {
    let graph = conflict_graph(schedule);
    let mut indegree: BTreeMap<u32, usize> = graph.keys().map(|&k| (k, 0)).collect();
    for edges in graph.values() {
        for &target in edges { *indegree.get_mut(&target).unwrap() += 1; }
    }
    let mut remaining: BTreeSet<u32> = graph.keys().copied().collect();
    let mut result = Vec::with_capacity(remaining.len());
    while !remaining.is_empty() {
        let ready = remaining.iter().copied().find(|t| indegree[t] == 0)?;
        remaining.remove(&ready);
        result.push(ready);
        if let Some(edges) = graph.get(&ready) {
            for &target in edges { *indegree.get_mut(&target).unwrap() -= 1; }
        }
    }
    Some(result)
}

pub fn is_conflict_serializable(schedule: &[ScheduledOp]) -> bool {
    serial_order(schedule).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serial_schedule_is_serializable() {
        let schedule = vec![
            ScheduledOp { txn: 1, op: Op::Write(1) },
            ScheduledOp { txn: 1, op: Op::Read(2) },
            ScheduledOp { txn: 2, op: Op::Read(1) },
            ScheduledOp { txn: 2, op: Op::Write(2) },
        ];
        assert!(is_conflict_serializable(&schedule));
        assert_eq!(serial_order(&schedule), Some(vec![1, 2]));
    }

    #[test]
    fn write_skew_cycle_is_not_serializable() {
        let schedule = vec![
            ScheduledOp { txn: 1, op: Op::Write(1) },
            ScheduledOp { txn: 2, op: Op::Read(1) },
            ScheduledOp { txn: 2, op: Op::Write(2) },
            ScheduledOp { txn: 1, op: Op::Read(2) },
        ];
        assert!(!is_conflict_serializable(&schedule));
        assert_eq!(serial_order(&schedule), None);
        let graph = conflict_graph(&schedule);
        assert!(graph[&1].contains(&2) && graph[&2].contains(&1));
    }
}
