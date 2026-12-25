//! Project 113: Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler
//!
//! Pure-`std` dataflow-graph HLS pipeline stage scheduler supporting ASAP
//! scheduling, multiplier-resource-constrained scheduling, and cycle detection.

use std::collections::{HashMap, VecDeque};

/// Hardware operator category for resource-constrained scheduling.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    Add,
    Sub,
    Shift,
    Mul,
}

/// One node in the synthesizable dataflow IR DAG.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IrNode {
    pub id: usize,
    pub kind: OpKind,
    pub latency: usize,
    pub deps: Vec<usize>,
}

/// Assigned pipeline start cycle for each node (indexed by node position).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schedule {
    pub start_cycles: Vec<usize>,
    pub total_latency: usize,
}

/// Scheduling error (cycle or invalid dependency reference).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduleError {
    pub reason: String,
}

fn topo_order(nodes: &[IrNode]) -> Result<(Vec<usize>, Vec<Vec<usize>>), ScheduleError> {
    let n = nodes.len();
    let mut id_to_idx = HashMap::with_capacity(n);
    for (idx, node) in nodes.iter().enumerate() {
        id_to_idx.insert(node.id, idx);
    }

    let mut indeg = vec![0usize; n];
    let mut dep_indices = vec![Vec::new(); n];
    let mut succ = vec![Vec::new(); n];

    for (idx, node) in nodes.iter().enumerate() {
        for &dep_id in &node.deps {
            let Some(&d_idx) = id_to_idx.get(&dep_id) else {
                return Err(ScheduleError {
                    reason: format!("unknown dependency id {dep_id}"),
                });
            };
            dep_indices[idx].push(d_idx);
            succ[d_idx].push(idx);
            indeg[idx] += 1;
        }
    }

    let mut q: VecDeque<usize> = indeg
        .iter()
        .enumerate()
        .filter_map(|(i, &d)| if d == 0 { Some(i) } else { None })
        .collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = q.pop_front() {
        order.push(u);
        for &v in &succ[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                q.push_back(v);
            }
        }
    }

    if order.len() != n {
        return Err(ScheduleError {
            reason: "cycle detected in dataflow graph".into(),
        });
    }
    Ok((order, dep_indices))
}

/// Computes an As-Soon-As-Possible (ASAP) schedule with unlimited resources.
pub fn schedule_asap(nodes: &[IrNode]) -> Result<Schedule, ScheduleError> {
    let (order, dep_indices) = topo_order(nodes)?;
    let mut start_cycles = vec![0usize; nodes.len()];
    let mut total_latency = 0usize;

    for u in order {
        let earliest = dep_indices[u]
            .iter()
            .map(|&d| start_cycles[d] + nodes[d].latency)
            .max()
            .unwrap_or(0);
        start_cycles[u] = earliest;
        total_latency = total_latency.max(earliest + nodes[u].latency);
    }

    Ok(Schedule {
        start_cycles,
        total_latency,
    })
}

/// Computes a dependency-respecting schedule allowing at most `max_muls_per_cycle`
/// `OpKind::Mul` operations to start in the same pipeline cycle.
pub fn schedule_resource_constrained(
    nodes: &[IrNode],
    max_muls_per_cycle: usize,
) -> Result<Schedule, ScheduleError> {
    if max_muls_per_cycle == 0 && nodes.iter().any(|n| n.kind == OpKind::Mul) {
        return Err(ScheduleError {
            reason: "max_muls_per_cycle must be >= 1 when Mul nodes exist".into(),
        });
    }
    let (order, dep_indices) = topo_order(nodes)?;
    let mut start_cycles = vec![0usize; nodes.len()];
    let mut mul_usage: HashMap<usize, usize> = HashMap::new();
    let mut total_latency = 0usize;

    for u in order {
        let mut cycle = dep_indices[u]
            .iter()
            .map(|&d| start_cycles[d] + nodes[d].latency)
            .max()
            .unwrap_or(0);
        if nodes[u].kind == OpKind::Mul {
            while *mul_usage.get(&cycle).unwrap_or(&0) >= max_muls_per_cycle {
                cycle += 1;
            }
            *mul_usage.entry(cycle).or_insert(0) += 1;
        }
        start_cycles[u] = cycle;
        total_latency = total_latency.max(cycle + nodes[u].latency);
    }

    Ok(Schedule {
        start_cycles,
        total_latency,
    })
}
