//! Project 81: Preemptive #![no_std] Operating System Kernel
//!
//! Pure-`std` simulation of x86_64 4-level virtual memory address splitting
//! and a round-robin preemptive task scheduler.

use std::collections::VecDeque;

/// Indices extracted from a 48-bit canonical x86_64 virtual address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageIndices {
    pub pml4: u16,
    pub pdpt: u16,
    pub pd: u16,
    pub pt: u16,
    pub offset: u16,
}

/// Returns `true` if `vaddr` is a valid canonical 48-bit x86_64 virtual address
/// (bits 63..=48 match bit 47).
pub fn is_canonical(vaddr: u64) -> bool {
    let sign_extended = ((vaddr as i64) << 16) >> 16;
    sign_extended as u64 == vaddr
}

/// Splits a canonical virtual address into its 4-level page-table indices and 12-bit page offset.
/// Returns `None` if `vaddr` is non-canonical.
pub fn split_vaddr(vaddr: u64) -> Option<PageIndices> {
    if !is_canonical(vaddr) {
        return None;
    }
    Some(PageIndices {
        pml4: ((vaddr >> 39) & 0x1ff) as u16,
        pdpt: ((vaddr >> 30) & 0x1ff) as u16,
        pd: ((vaddr >> 21) & 0x1ff) as u16,
        pt: ((vaddr >> 12) & 0x1ff) as u16,
        offset: (vaddr & 0xfff) as u16,
    })
}

/// Reconstructs a canonical 64-bit virtual address from its 4-level page-table indices and offset.
/// Masks inputs to their architectural bit widths (9 bits per index, 12 bits for offset).
pub fn join_vaddr(indices: PageIndices) -> u64 {
    let raw = ((u64::from(indices.pml4) & 0x1ff) << 39)
        | ((u64::from(indices.pdpt) & 0x1ff) << 30)
        | ((u64::from(indices.pd) & 0x1ff) << 21)
        | ((u64::from(indices.pt) & 0x1ff) << 12)
        | (u64::from(indices.offset) & 0xfff);
    (((raw as i64) << 16) >> 16) as u64
}

/// Execution state of a scheduled kernel task.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Exited,
}

/// Minimal task control block for preemptive time-slicing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub pid: u32,
    pub remaining_ticks: u32,
    pub state: TaskState,
}

/// Round-robin preemptive scheduler with a fixed time quantum.
pub struct Scheduler {
    quantum: u32,
    slice_used: u32,
    current: Option<Task>,
    ready: VecDeque<Task>,
}

impl Scheduler {
    /// Creates a scheduler with the given time quantum (minimum 1 tick).
    pub fn new(quantum: u32) -> Self {
        Self {
            quantum: quantum.max(1),
            slice_used: 0,
            current: None,
            ready: VecDeque::new(),
        }
    }

    /// Adds a new ready task with `total_ticks` of work to perform.
    pub fn spawn(&mut self, pid: u32, total_ticks: u32) {
        if total_ticks == 0 {
            return;
        }
        self.ready.push_back(Task {
            pid,
            remaining_ticks: total_ticks,
            state: TaskState::Ready,
        });
    }

    /// Advances the scheduler by one timer interrupt tick.
    /// Returns the PID that ran during this tick, or `None` if no runnable task exists.
    pub fn tick(&mut self) -> Option<u32> {
        if self.current.is_none() {
            let mut next = self.ready.pop_front()?;
            next.state = TaskState::Running;
            self.slice_used = 0;
            self.current = Some(next);
        }

        let mut task = self.current.take()?;
        let pid = task.pid;
        task.remaining_ticks -= 1;
        self.slice_used += 1;

        if task.remaining_ticks == 0 {
            self.slice_used = 0;
        } else if self.slice_used >= self.quantum && !self.ready.is_empty() {
            task.state = TaskState::Ready;
            self.ready.push_back(task);
            self.slice_used = 0;
        } else {
            if self.slice_used >= self.quantum {
                self.slice_used = 0;
            }
            self.current = Some(task);
        }

        Some(pid)
    }

    /// Returns the PID currently occupying the CPU, if any.
    pub fn current_pid(&self) -> Option<u32> {
        self.current.as_ref().map(|t| t.pid)
    }

    /// Returns the number of tasks that have not yet exited.
    pub fn live_tasks(&self) -> usize {
        self.ready.len() + usize::from(self.current.is_some())
    }
}
