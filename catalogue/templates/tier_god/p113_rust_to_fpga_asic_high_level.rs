//! Project 113: Rust-to-FPGA / ASIC High-Level Synthesis (HLS) Silicon Compiler
//!
//! Pure-`std` dataflow-graph HLS pipeline stage scheduler supporting ASAP
//! scheduling, multiplier-resource-constrained scheduling, and cycle detection.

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

/// Computes an As-Soon-As-Possible (ASAP) schedule with unlimited resources.
pub fn schedule_asap(nodes: &[IrNode]) -> Result<Schedule, ScheduleError> {
    let _ = nodes;
    todo!("topologically schedule nodes at earliest dependency-safe cycle")
}

/// Computes a dependency-respecting schedule allowing at most `max_muls_per_cycle`
/// `OpKind::Mul` operations to start in the same pipeline cycle.
pub fn schedule_resource_constrained(
    nodes: &[IrNode],
    max_muls_per_cycle: usize,
) -> Result<Schedule, ScheduleError> {
    let _ = (nodes, max_muls_per_cycle);
    todo!("list-schedule nodes while capping Mul starts per cycle")
}
